use axum::{
    body::Bytes,
    extract::State,
    http::{HeaderMap, StatusCode},
};
use hmac::{Hmac, Mac};
use serde::{Deserialize, Serialize};
use sha2::Sha256;
use std::{
    fs,
    path::{Path, PathBuf},
    sync::Arc,
};
use tokio::sync::RwLock;

use crate::support::{try_fetch_sponsor_stats_via_scrape, try_fetch_sponsors_list_via_scrape};

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct SponsorRecord {
    pub login: String,
    pub monthly_price_in_cents: i64,
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct SponsorsStore {
    pub current: Vec<SponsorRecord>,
    /// One-time donors.
    pub past: Vec<SponsorRecord>,
    /// Sponsors who used to give monthly and have since stopped.
    #[serde(default)]
    pub past_monthly: Vec<SponsorRecord>,
}

fn has(list: &[SponsorRecord], login: &str) -> bool {
    list.iter().any(|r| r.login.eq_ignore_ascii_case(login))
}

/// Former monthly sponsors from before the store tracked them separately.
/// GitHub's public page lumps every past sponsor together, so these can't be
/// told apart from one-time donors automatically.
const KNOWN_FORMER_MONTHLY: &[&str] = &["m110", "ozanshx", "nmariscal86", "SeriousPassenger"];

/// One-time donors who once showed up as current on GitHub (GitHub lists
/// one-time sponsors there for a while), so they must not be treated as
/// former monthly sponsors.
const KNOWN_ONE_TIME: &[&str] = &["peachey2k2"];

/// Move any known former monthly sponsor out of the one-time list, and any
/// known one-time donor out of the past monthly list.
fn migrate_former_monthly(store: &mut SponsorsStore) {
    for &login in KNOWN_ONE_TIME {
        if let Some(pos) = store
            .past_monthly
            .iter()
            .position(|r| r.login.eq_ignore_ascii_case(login))
        {
            let record = store.past_monthly.remove(pos);
            if !has(&store.past, login) {
                store.past.push(record);
            }
        }
    }
    for &login in KNOWN_FORMER_MONTHLY {
        if has(&store.current, login) {
            continue;
        }
        if let Some(pos) = store
            .past
            .iter()
            .position(|r| r.login.eq_ignore_ascii_case(login))
        {
            let record = store.past.remove(pos);
            if !has(&store.past_monthly, login) {
                store.past_monthly.push(record);
            }
        }
    }
}

pub type SponsorsState = Arc<RwLock<SponsorsStore>>;

#[derive(Clone)]
pub struct WebhookConfig {
    pub secret: Arc<String>,
    pub state_path: Arc<PathBuf>,
}

fn load(path: &Path) -> Option<SponsorsStore> {
    let data = fs::read_to_string(path).ok()?;
    serde_json::from_str(&data).ok()
}

fn persist(path: &Path, store: &SponsorsStore) {
    if let Ok(json) = serde_json::to_string_pretty(store) {
        let _ = fs::write(path, json);
    }
}

pub async fn load_or_bootstrap(path: &Path) -> SponsorsState {
    let mut store = load(path).unwrap_or_default();
    migrate_former_monthly(&mut store);
    let state = Arc::new(RwLock::new(store));
    sync_from_github(&state, path).await;
    state
}

/// How often the stored sponsor list is reconciled against the public GitHub
/// Sponsors page. Webhooks give instant updates, but if one is missed (or the
/// webhook isn't delivering at all) this keeps the site from going stale.
const SYNC_INTERVAL: std::time::Duration = std::time::Duration::from_secs(60 * 60);

pub fn spawn_periodic_sync(state: SponsorsState, path: PathBuf) {
    tokio::spawn(async move {
        let mut interval = tokio::time::interval(SYNC_INTERVAL);
        interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
        interval.tick().await; // first tick fires immediately; startup already synced
        loop {
            interval.tick().await;
            sync_from_github(&state, &path).await;
        }
    });
}

/// Reconcile the store with the public sponsors page. The page is the source
/// of truth for *who* is a current/past public sponsor; private sponsors never
/// appear there, so they can never leak in through this path. If the page
/// can't be fetched or parsed, the store is left untouched.
pub async fn sync_from_github(state: &SponsorsState, path: &Path) {
    let Some(list) = try_fetch_sponsors_list_via_scrape().await else {
        eprintln!("sponsors sync: could not read GitHub sponsors page; keeping stored data");
        return;
    };
    let stats = try_fetch_sponsor_stats_via_scrape().await;

    let updated = {
        let mut store = state.write().await;
        reconcile(
            &mut store,
            &list.current,
            &list.past,
            stats.map(|s| s.current_monthly_income),
        );
        store.clone()
    };
    persist(path, &updated);
}

fn reconcile(
    store: &mut SponsorsStore,
    current: &[String],
    past: &[String],
    monthly_income_dollars: Option<u32>,
) {
    let find = |list: &[SponsorRecord], login: &str| {
        list.iter()
            .find(|r| r.login.eq_ignore_ascii_case(login))
            .map(|r| r.monthly_price_in_cents)
    };

    // GitHub only exposes the overall goal progress, not per-sponsor amounts,
    // so spread the total evenly (same approach as the original bootstrap).
    let per_sponsor_cents = match monthly_income_dollars {
        Some(income) if !current.is_empty() => (income as i64 * 100) / current.len() as i64,
        _ => 0,
    };

    let new_current: Vec<SponsorRecord> = current
        .iter()
        .map(|login| SponsorRecord {
            login: login.clone(),
            monthly_price_in_cents: if monthly_income_dollars.is_some() {
                per_sponsor_cents
            } else {
                find(&store.current, login).unwrap_or(0)
            },
        })
        .collect();

    // Anyone who dropped out of the current list was a monthly sponsor, so
    // they become a past monthly sponsor (not a one-time donor).
    for old in &store.current {
        let still_current = current.iter().any(|l| l.eq_ignore_ascii_case(&old.login));
        if still_current {
            continue;
        }
        let one_time = KNOWN_ONE_TIME
            .iter()
            .any(|l| l.eq_ignore_ascii_case(&old.login));
        if one_time {
            if !has(&store.past, &old.login) {
                store.past.push(old.clone());
            }
        } else if !has(&store.past_monthly, &old.login) {
            store.past_monthly.push(old.clone());
        }
    }

    // A former monthly sponsor who came back is current again.
    store
        .past_monthly
        .retain(|r| !current.iter().any(|l| l.eq_ignore_ascii_case(&r.login)));

    // GitHub's past section mixes former monthly and one-time sponsors; anyone
    // not already known as former monthly is treated as one-time. It's also
    // paginated, so only add — never drop history beyond the first page.
    for login in past {
        if !has(&store.past, login) && !has(&store.past_monthly, login) {
            store.past.push(SponsorRecord {
                login: login.clone(),
                monthly_price_in_cents: 0,
            });
        }
    }

    store.current = new_current;
}

#[derive(Debug, Deserialize)]
struct SponsorshipEvent {
    action: String,
    sponsorship: SponsorshipPayload,
}

#[derive(Debug, Deserialize)]
struct SponsorshipPayload {
    sponsor: SponsorUser,
    tier: SponsorshipTier,
    // GitHub sends "public" or "private" depending on whether the sponsor chose
    // to make their sponsorship visible. Absent on some events (e.g. ping).
    #[serde(default)]
    privacy_level: Option<String>,
}

impl SponsorshipPayload {
    fn is_private(&self) -> bool {
        self.privacy_level.as_deref() == Some("private")
    }
}

#[derive(Debug, Deserialize)]
struct SponsorUser {
    login: String,
}

#[derive(Debug, Deserialize)]
struct SponsorshipTier {
    monthly_price_in_cents: i64,
    is_one_time: bool,
}

fn apply_event(store: &mut SponsorsStore, event: &SponsorshipEvent) {
    let login = &event.sponsorship.sponsor.login;
    let monthly_price_in_cents = event.sponsorship.tier.monthly_price_in_cents;

    // Private sponsors must never be stored or displayed, regardless of action.
    // "edited" fires when a sponsor flips their visibility, so this also removes
    // anyone who was public and later chose to go private.
    if event.sponsorship.is_private() {
        store
            .current
            .retain(|r| !r.login.eq_ignore_ascii_case(login));
        store.past.retain(|r| !r.login.eq_ignore_ascii_case(login));
        store
            .past_monthly
            .retain(|r| !r.login.eq_ignore_ascii_case(login));
        return;
    }

    match event.action.as_str() {
        "created" => {
            let record = SponsorRecord {
                login: login.clone(),
                monthly_price_in_cents,
            };

            if event.sponsorship.tier.is_one_time {
                // One-time donations are permanent history; only dedup within
                // the one-time list, leaving any monthly record intact.
                store.past.retain(|r| !r.login.eq_ignore_ascii_case(login));
                store.past.push(record);
            } else {
                // A new monthly sponsorship must not erase a past one-time
                // donation. The sponsor stays in both lists.
                store
                    .current
                    .retain(|r| !r.login.eq_ignore_ascii_case(login));
                store
                    .past_monthly
                    .retain(|r| !r.login.eq_ignore_ascii_case(login));
                store.current.push(record);
            }
        }
        "cancelled" => {
            if let Some(pos) = store
                .current
                .iter()
                .position(|r| r.login.eq_ignore_ascii_case(login))
            {
                let mut record = store.current.remove(pos);
                record.monthly_price_in_cents = monthly_price_in_cents;
                store
                    .past_monthly
                    .retain(|r| !r.login.eq_ignore_ascii_case(login));
                store.past_monthly.push(record);
            }
        }
        "tier_changed" | "edited" => {
            if let Some(r) = store
                .current
                .iter_mut()
                .find(|r| r.login.eq_ignore_ascii_case(login))
            {
                r.monthly_price_in_cents = monthly_price_in_cents;
            }
        }
        _ => {}
    }
}

fn hex_decode(hex: &str) -> Option<Vec<u8>> {
    if hex.len() % 2 != 0 {
        return None;
    }

    let chars: Vec<char> = hex.chars().collect();
    let mut bytes = Vec::with_capacity(chars.len() / 2);

    for pair in chars.chunks(2) {
        let hi = pair[0].to_digit(16)?;
        let lo = pair[1].to_digit(16)?;
        bytes.push(((hi << 4) | lo) as u8);
    }

    Some(bytes)
}

fn verify_signature(secret: &[u8], body: &[u8], header_value: &str) -> bool {
    let Some(hex_sig) = header_value.strip_prefix("sha256=") else {
        return false;
    };
    let Some(sig_bytes) = hex_decode(hex_sig) else {
        return false;
    };
    let Ok(mut mac) = Hmac::<Sha256>::new_from_slice(secret) else {
        return false;
    };

    mac.update(body);
    mac.verify_slice(&sig_bytes).is_ok()
}

pub async fn webhook_handler(
    State(sponsors): State<SponsorsState>,
    State(config): State<WebhookConfig>,
    headers: HeaderMap,
    body: Bytes,
) -> StatusCode {
    if config.secret.is_empty() {
        return StatusCode::SERVICE_UNAVAILABLE;
    }

    let Some(signature) = headers
        .get("X-Hub-Signature-256")
        .and_then(|v| v.to_str().ok())
    else {
        return StatusCode::BAD_REQUEST;
    };

    if !verify_signature(config.secret.as_bytes(), &body, signature) {
        return StatusCode::UNAUTHORIZED;
    }

    if headers.get("X-GitHub-Event").and_then(|v| v.to_str().ok()) == Some("ping") {
        return StatusCode::OK;
    }

    let Ok(event) = serde_json::from_slice::<SponsorshipEvent>(&body) else {
        return StatusCode::BAD_REQUEST;
    };

    let updated = {
        let mut store = sponsors.write().await;
        apply_event(&mut store, &event);
        store.clone()
    };
    persist(&config.state_path, &updated);

    StatusCode::OK
}

#[cfg(test)]
mod sync_tests {
    use super::*;

    fn rec(login: &str, cents: i64) -> SponsorRecord {
        SponsorRecord {
            login: login.into(),
            monthly_price_in_cents: cents,
        }
    }
    fn s(v: &[&str]) -> Vec<String> {
        v.iter().map(|x| x.to_string()).collect()
    }

    #[test]
    fn reconcile_moves_dropped_to_past_and_adds_new() {
        let mut store = SponsorsStore {
            current: vec![rec("a", 222), rec("b", 222)],
            past: vec![rec("old", 0)],
            past_monthly: vec![rec("back", 0)],
        };
        reconcile(
            &mut store,
            &s(&["b", "new", "back"]),
            &s(&["x", "a"]),
            Some(60),
        );

        let cur: Vec<_> = store
            .current
            .iter()
            .map(|r| (r.login.as_str(), r.monthly_price_in_cents))
            .collect();
        assert_eq!(cur, vec![("b", 2000), ("new", 2000), ("back", 2000)]);
        let names = |l: &[SponsorRecord]| l.iter().map(|r| r.login.clone()).collect::<Vec<_>>();
        // "a" stopped monthly: past monthly, not one-time, even though GitHub
        // lists them under past sponsors.
        assert_eq!(names(&store.past_monthly), vec!["a"]);
        assert_eq!(names(&store.past), vec!["old", "x"]);
    }

    #[test]
    fn migration_moves_known_former_monthly_out_of_one_time() {
        let mut store = SponsorsStore {
            current: vec![],
            past: vec![rec("m110", 0), rec("arda2k3", 0)],
            past_monthly: vec![rec("peachey2k2", 0)],
        };
        migrate_former_monthly(&mut store);
        let names = |l: &[SponsorRecord]| l.iter().map(|r| r.login.clone()).collect::<Vec<_>>();
        assert_eq!(names(&store.past), vec!["arda2k3", "peachey2k2"]);
        assert_eq!(names(&store.past_monthly), vec!["m110"]);
    }
}
