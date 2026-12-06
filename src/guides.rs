use leptos::prelude::*;
use leptos_fluent::move_tr;

use crate::download::Snippet;
use crate::icons::Icon;
use crate::shell::internal_href;

/// One row of the guides index and one `/guides/:service` page.
pub struct Guide {
    pub slug: &'static str,
    pub name: &'static str,
    pub canonical: &'static str,
}

pub static GUIDES: [Guide; 10] = [
    Guide {
        slug: "nextcloud",
        name: "Nextcloud",
        canonical: "https://kopuz.moe/guides/nextcloud",
    },
    Guide {
        slug: "smb",
        name: "SMB and NAS",
        canonical: "https://kopuz.moe/guides/smb",
    },
    Guide {
        slug: "youtube-music",
        name: "YouTube Music",
        canonical: "https://kopuz.moe/guides/youtube-music",
    },
    Guide {
        slug: "apple-music",
        name: "Apple Music",
        canonical: "https://kopuz.moe/guides/apple-music",
    },
    Guide {
        slug: "soundcloud",
        name: "SoundCloud",
        canonical: "https://kopuz.moe/guides/soundcloud",
    },
    Guide {
        slug: "spotify",
        name: "Spotify",
        canonical: "https://kopuz.moe/guides/spotify",
    },
    Guide {
        slug: "clippsly",
        name: "Clippsly",
        canonical: "https://kopuz.moe/guides/clippsly",
    },
    Guide {
        slug: "audio-cds",
        name: "Audio CDs",
        canonical: "https://kopuz.moe/guides/audio-cds",
    },
    Guide {
        slug: "settings",
        name: "Settings and files",
        canonical: "https://kopuz.moe/guides/settings",
    },
    Guide {
        slug: "logs",
        name: "Logs and bug reports",
        canonical: "https://kopuz.moe/guides/logs",
    },
];

pub fn guide_by_slug(slug: &str) -> Option<&'static Guide> {
    GUIDES.iter().find(|guide| guide.slug == slug)
}

fn guide_href(slug: &str) -> String {
    internal_href(&format!("/guides/{slug}"))
}

pub(crate) fn guide_description(slug: &str) -> Signal<String> {
    match slug {
        "nextcloud" => move_tr!("guide-nextcloud-meta-desc"),
        "youtube-music" => move_tr!("guide-ytmusic-meta-desc"),
        "apple-music" => move_tr!("guide-applemusic-meta-desc"),
        "soundcloud" => move_tr!("guide-soundcloud-meta-desc"),
        "smb" => move_tr!("guide-smb-meta-desc"),
        "clippsly" => move_tr!("guide-clippsly-meta-desc"),
        "audio-cds" => move_tr!("guide-audiocd-meta-desc"),
        "settings" => move_tr!("guide-settings-meta-desc"),
        "logs" => move_tr!("guide-logs-meta-desc"),
        _ => move_tr!("guide-spotify-meta-desc"),
    }
}

fn guide_summary(slug: &str) -> Signal<String> {
    match slug {
        "nextcloud" => move_tr!("guide-nextcloud-summary"),
        "youtube-music" => move_tr!("guide-ytmusic-summary"),
        "apple-music" => move_tr!("guide-applemusic-summary"),
        "soundcloud" => move_tr!("guide-soundcloud-summary"),
        "smb" => move_tr!("guide-smb-summary"),
        "clippsly" => move_tr!("guide-clippsly-summary"),
        "audio-cds" => move_tr!("guide-audiocd-summary"),
        "settings" => move_tr!("guide-settings-summary"),
        "logs" => move_tr!("guide-logs-summary"),
        _ => move_tr!("guide-spotify-summary"),
    }
}

/// The guides index. The ids are the anchors the single-page guides used, so
/// links to `/guides#spotify` still land on the right row.
#[component]
pub fn GuideIndex() -> impl IntoView {
    view! {
        <ul class="guide-index">
            {GUIDES.iter().map(|guide| {
                let (anchor, icon) = match guide.slug {
                    "youtube-music" => ("ytmusic", "youtube-music"),
                    "apple-music" => ("applemusic", "apple-music"),
                    "smb" => ("smb", "hard-drive"),
                    "clippsly" => ("clippsly", "cloud"),
                    "audio-cds" => ("audio-cds", "disc"),
                    "settings" => ("settings", "folder"),
                    "logs" => ("logs", "info"),
                    slug => (slug, slug),
                };
                view! {
                    <li id=anchor>
                        <a href=guide_href(guide.slug)>
                            <Icon name=icon size=20/>
                            <span class="guide-index-copy">
                                <span class="guide-index-name">{guide.name}</span>
                                <span class="guide-index-desc">{guide_summary(guide.slug)}</span>
                            </span>
                            <Icon name="chevron-right" size=16 class="guide-index-go"/>
                        </a>
                    </li>
                }
            }).collect_view()}
        </ul>
    }
}

#[component]
fn GuideSide(current: &'static str) -> impl IntoView {
    view! {
        <nav class="guide-side" aria-label=move_tr!("guides-title")>
            {GUIDES
                .iter()
                .map(|guide| {
                    let is_current = guide.slug == current;
                    view! {
                        <a
                            href=guide_href(guide.slug)
                            class="guide-side-link"
                            class:is-current=is_current
                            aria-current=is_current.then_some("page")
                        >
                            {guide.name}
                        </a>
                    }
                })
                .collect_view()}
        </nav>
    }
}

#[component]
pub fn GuideArticle(guide: &'static Guide) -> impl IntoView {
    view! {
        <section class="sec guide-page" data-title=guide.name>
            <div class="wrap guide-layout">
                <GuideSide current=guide.slug/>
                <div class="guide-main">
                    <h1>{guide.name}</h1>
                    {match guide.slug {
                        "nextcloud" => view! { <NextcloudGuide/> }.into_any(),
                        "youtube-music" => view! { <YtMusic/> }.into_any(),
                        "apple-music" => view! { <AppleMusicGuide/> }.into_any(),
                        "soundcloud" => view! { <SoundCloud/> }.into_any(),
                        "smb" => view! { <SmbGuide/> }.into_any(),
                        "clippsly" => view! { <ClippslyGuide/> }.into_any(),
                        "audio-cds" => view! { <AudioCdGuide/> }.into_any(),
                        "settings" => view! { <SettingsGuide/> }.into_any(),
                        "logs" => view! { <LogsGuide/> }.into_any(),
                        _ => view! { <SpotifyGuide/> }.into_any(),
                    }}
                </div>
            </div>
        </section>
    }
}

#[component]
fn NextcloudGuide() -> impl IntoView {
    view! {
        <p class="lede">{move_tr!("nextcloud-subtitle")}</p>
        <div class="guide-blocks">
            <div>
                <h2>{move_tr!("nextcloud-connect-title")}</h2>
                <p class="prose">{move_tr!("nextcloud-connect-desc")}</p>
            </div>
            <div>
                <h2>{move_tr!("nextcloud-folders-title")}</h2>
                <p class="prose">{move_tr!("nextcloud-folders-desc")}</p>
            </div>
            <div>
                <h2>{move_tr!("nextcloud-webdav-title")}</h2>
                <p class="prose">{move_tr!("nextcloud-webdav-desc")}</p>
            </div>
            <div>
                <h2>{move_tr!("nextcloud-playback-title")}</h2>
                <p class="prose">{move_tr!("nextcloud-playback-desc")}</p>
            </div>
        </div>
    }
}

#[component]
fn YtMusic() -> impl IntoView {
    view! {
        <p class="lede">{move_tr!("ytmusic-subtitle")}</p>
        <div class="guide-blocks">
            <div>
                <h2>{move_tr!("ytmusic-token-title")}</h2>
                <p class="prose">{move_tr!("ytmusic-token-desc")}</p>
            </div>
            <div>
                <h2>{move_tr!("ytmusic-signin-title")}</h2>
                <p class="prose">{move_tr!("ytmusic-signin-desc")}</p>
                <p class="prose guide-aside">{move_tr!("ytmusic-signin-note")}</p>
            </div>
            <div>
                <h2>{move_tr!("ytmusic-anon-title")}</h2>
                <p class="prose">{move_tr!("ytmusic-anon-desc")}</p>
            </div>
            <div>
                <h2>{move_tr!("ytmusic-premium-title")}</h2>
                <p class="prose">{move_tr!("ytmusic-premium-desc")}</p>
            </div>
        </div>
    }
}

#[component]
fn AppleMusicGuide() -> impl IntoView {
    view! {
        <p class="lede">{move_tr!("applemusic-subtitle")}</p>
        <div class="guide-blocks">
            <div>
                <h2>{move_tr!("applemusic-signin-title")}</h2>
                <p class="prose">{move_tr!("applemusic-signin-desc")}</p>
            </div>
            <div>
                <h2>{move_tr!("applemusic-playback-title")}</h2>
                <p class="prose">{move_tr!("applemusic-playback-desc")}</p>
            </div>
            <div>
                <h2>{move_tr!("applemusic-features-title")}</h2>
                <p class="prose">{move_tr!("applemusic-features-desc")}</p>
            </div>
            <div>
                <h2>{move_tr!("applemusic-android-title")}</h2>
                <p class="prose">{move_tr!("applemusic-android-desc")}</p>
            </div>
        </div>
    }
}

#[component]
fn SoundCloud() -> impl IntoView {
    view! {
        <p class="lede">{move_tr!("soundcloud-subtitle")}</p>
        <div class="guide-blocks">
            <div>
                <h2>{move_tr!("soundcloud-signin-title")}</h2>
                <p class="prose">{move_tr!("soundcloud-signin-desc")}</p>
            </div>
            <div>
                <h2>{move_tr!("soundcloud-features-title")}</h2>
                <p class="prose">{move_tr!("soundcloud-features-desc")}</p>
            </div>
        </div>
    }
}

#[component]
fn SmbGuide() -> impl IntoView {
    view! {
        <p class="lede">{move_tr!("smb-subtitle")}</p>
        <div class="guide-blocks">
            <div>
                <h2>{move_tr!("smb-share-title")}</h2>
                <p class="prose">{move_tr!("smb-share-desc")}</p>
                <code class="guide-value">"smb://nas/Music"</code>
                <p class="prose guide-aside">{move_tr!("smb-share-port")}</p>
                <code class="guide-value">"smb://nas:1445/Music"</code>
            </div>
            <div>
                <h2>{move_tr!("smb-signin-title")}</h2>
                <p class="prose">{move_tr!("smb-signin-desc")}</p>
            </div>
            <div>
                <h2>{move_tr!("smb-library-title")}</h2>
                <p class="prose">{move_tr!("smb-library-desc")}</p>
            </div>
            <div>
                <h2>{move_tr!("smb-limits-title")}</h2>
                <p class="prose">{move_tr!("smb-limits-desc")}</p>
            </div>
        </div>
    }
}

#[component]
fn ClippslyGuide() -> impl IntoView {
    view! {
        <p class="lede">{move_tr!("clippsly-subtitle")}</p>
        <div class="guide-blocks">
            <div>
                <h2>{move_tr!("clippsly-signin-title")}</h2>
                <p class="prose">{move_tr!("clippsly-signin-desc")}</p>
            </div>
            <div>
                <h2>{move_tr!("clippsly-locker-title")}</h2>
                <p class="prose">{move_tr!("clippsly-locker-desc")}</p>
            </div>
            <div>
                <h2>{move_tr!("clippsly-upload-title")}</h2>
                <p class="prose">{move_tr!("clippsly-upload-desc")}</p>
                <p class="prose guide-aside">{move_tr!("clippsly-bonus")}</p>
            </div>
            <div>
                <h2>{move_tr!("clippsly-limits-title")}</h2>
                <p class="prose">{move_tr!("clippsly-limits-desc")}</p>
            </div>
        </div>
        <a
            class="text-link guide-link"
            href="https://clippsly.app"
            target="_blank"
            rel="noopener noreferrer"
        >
            {move_tr!("clippsly-site")}
        </a>
    }
}

/// A link that leaves the site, styled like the other guide links.
#[component]
fn OutLink(href: &'static str, children: Children) -> impl IntoView {
    view! {
        <a class="text-link guide-link" href=href target="_blank" rel="noopener noreferrer">
            {children()}
        </a>
    }
}

#[component]
fn SpotifyGuide() -> impl IntoView {
    view! {
        <p class="lede">{move_tr!("spotify-guide-subtitle")}</p>
        <div class="guide-blocks">
            <div>
                <h2>{move_tr!("spotify-ways-title")}</h2>
                <ul class="guide-list">
                    <li>
                        <span class="guide-step-lead">{move_tr!("spotify-ways-builtin-lead")}</span>
                        {move_tr!("spotify-ways-builtin")}
                    </li>
                    <li>
                        <span class="guide-step-lead">{move_tr!("spotify-ways-plugin-lead")}</span>
                        {move_tr!("spotify-ways-plugin")}
                    </li>
                </ul>
                <OutLink href="https://github.com/FormalSnake/kopuz-plugin-spotify">
                    {move_tr!("spotify-plugin-link")}
                </OutLink>
            </div>
            <div>
                <h2>{move_tr!("spotify-before-title")}</h2>
                <ul class="guide-list">
                    <li>
                        <span class="guide-step-lead">{move_tr!("spotify-before-premium-lead")}</span>
                        {move_tr!("spotify-before-premium")}
                    </li>
                    <li>
                        <span class="guide-step-lead">{move_tr!("spotify-before-client-lead")}</span>
                        {move_tr!("spotify-before-client")}
                    </li>
                    <li>
                        <span class="guide-step-lead">{move_tr!("spotify-before-browser-lead")}</span>
                        {move_tr!("spotify-before-browser")}
                    </li>
                </ul>
                <p class="prose guide-aside guide-after-list">{move_tr!("spotify-helium-note")}</p>
            </div>
            <div>
                <h2>{move_tr!("spotify-app-title")}</h2>
                <ol class="guide-steps">
                    <li>
                        <span class="guide-step-lead">{move_tr!("spotify-app-1-title")}</span>
                        {move_tr!("spotify-app-1-desc")}
                        <code class="guide-value">"developer.spotify.com/dashboard"</code>
                    </li>
                    <li>
                        <span class="guide-step-lead">{move_tr!("spotify-app-2-title")}</span>
                        {move_tr!("spotify-app-2-desc")}
                    </li>
                    <li>
                        <span class="guide-step-lead">{move_tr!("spotify-app-3-title")}</span>
                        {move_tr!("spotify-app-3-desc")}
                        <code class="guide-value">"http://127.0.0.1:8898/callback"</code>
                        <span class="guide-step-note">{move_tr!("spotify-app-3-note")}</span>
                    </li>
                    <li>
                        <span class="guide-step-lead">{move_tr!("spotify-app-4-title")}</span>
                        {move_tr!("spotify-app-4-desc")}
                    </li>
                    <li>
                        <span class="guide-step-lead">{move_tr!("spotify-app-5-title")}</span>
                        {move_tr!("spotify-app-5-desc")}
                    </li>
                    <li>
                        <span class="guide-step-lead">{move_tr!("spotify-app-6-title")}</span>
                        {move_tr!("spotify-app-6-desc")}
                    </li>
                </ol>
                <p class="prose guide-aside guide-after-list">{move_tr!("spotify-devmode-note")}</p>
            </div>
            <div>
                <h2>{move_tr!("spotify-add-title")}</h2>
                <p class="prose">{move_tr!("spotify-add-desc")}</p>
            </div>
            <div>
                <h2>{move_tr!("spotify-play-title")}</h2>
                <p class="prose">{move_tr!("spotify-play-tab")}</p>
                <p class="prose guide-aside">{move_tr!("spotify-play-click")}</p>
                <p class="prose">{move_tr!("spotify-play-connect")}</p>
            </div>
            <div>
                <h2>{move_tr!("spotify-settings-title")}</h2>
                <ul class="guide-list">
                    <li>
                        <span class="guide-step-lead">{move_tr!("spotify-settings-browser-lead")}</span>
                        {move_tr!("spotify-settings-browser")}
                    </li>
                    <li>
                        <span class="guide-step-lead">{move_tr!("spotify-settings-device-lead")}</span>
                        {move_tr!("spotify-settings-device")}
                    </li>
                </ul>
            </div>
            <div>
                <h2>{move_tr!("spotify-get-title")}</h2>
                <p class="prose">{move_tr!("spotify-get-desc")}</p>
            </div>
            <div>
                <h2>{move_tr!("spotify-limits-title")}</h2>
                <p class="prose">{move_tr!("spotify-limits-intro")}</p>
                <ul class="guide-list">
                    <li>{move_tr!("spotify-limit-search")}</li>
                    <li>{move_tr!("spotify-limit-playlists")}</li>
                    <li>{move_tr!("spotify-limit-followed")}</li>
                    <li>{move_tr!("spotify-limit-downloads")}</li>
                    <li>{move_tr!("spotify-limit-audio")}</li>
                </ul>
            </div>
            <div>
                <h2>{move_tr!("spotify-trouble-title")}</h2>
                <ul class="guide-list">
                    <li>
                        <span class="guide-step-lead">{move_tr!("spotify-trouble-browser-lead")}</span>
                        {move_tr!("spotify-trouble-browser")}
                    </li>
                    <li>
                        <span class="guide-step-lead">{move_tr!("spotify-trouble-signin-lead")}</span>
                        {move_tr!("spotify-trouble-signin")}
                    </li>
                    <li>
                        <span class="guide-step-lead">{move_tr!("spotify-trouble-friend-lead")}</span>
                        {move_tr!("spotify-trouble-friend")}
                    </li>
                    <li>
                        <span class="guide-step-lead">{move_tr!("spotify-trouble-auth-lead")}</span>
                        {move_tr!("spotify-trouble-auth")}
                    </li>
                    <li>
                        <span class="guide-step-lead">{move_tr!("spotify-trouble-discover-lead")}</span>
                        {move_tr!("spotify-trouble-discover")}
                    </li>
                    <li>
                        <span class="guide-step-lead">{move_tr!("spotify-trouble-tab-lead")}</span>
                        {move_tr!("spotify-trouble-tab")}
                    </li>
                </ul>
            </div>
        </div>
    }
}

#[component]
fn AudioCdGuide() -> impl IntoView {
    view! {
        <p class="lede">{move_tr!("audiocd-subtitle")}</p>
        <div class="guide-blocks">
            <div>
                <h2>{move_tr!("audiocd-setup-title")}</h2>
                <p class="prose">{move_tr!("audiocd-setup-desc")}</p>
                <ul class="guide-list">
                    <li>
                        <span class="guide-step-lead">"macOS"</span>
                        {move_tr!("audiocd-setup-macos")}
                    </li>
                    <li>
                        <span class="guide-step-lead">"Windows"</span>
                        {move_tr!("audiocd-setup-windows")}
                    </li>
                    <li>
                        <span class="guide-step-lead">"Linux"</span>
                        {move_tr!("audiocd-setup-linux")}
                    </li>
                </ul>
                <Snippet code="brew install libcdio-paranoia ffmpeg"/>
            </div>
            <div>
                <h2>{move_tr!("audiocd-play-title")}</h2>
                <p class="prose">{move_tr!("audiocd-play-desc")}</p>
                <p class="prose">{move_tr!("audiocd-play-eject")}</p>
            </div>
            <div>
                <h2>{move_tr!("audiocd-rip-title")}</h2>
                <ol class="guide-steps">
                    <li>{move_tr!("audiocd-rip-1")}</li>
                    <li>{move_tr!("audiocd-rip-2")}</li>
                    <li>{move_tr!("audiocd-rip-3")}</li>
                </ol>
                <p class="prose guide-aside guide-after-list">{move_tr!("audiocd-rip-note")}</p>
            </div>
            <div>
                <h2>{move_tr!("audiocd-meta-title")}</h2>
                <p class="prose">{move_tr!("audiocd-meta-desc")}</p>
            </div>
            <div>
                <h2>{move_tr!("audiocd-smooth-title")}</h2>
                <p class="prose">{move_tr!("audiocd-smooth-desc")}</p>
            </div>
            <div>
                <h2>{move_tr!("audiocd-limits-title")}</h2>
                <ul class="guide-list">
                    <li>{move_tr!("audiocd-limit-cdtext")}</li>
                    <li>{move_tr!("audiocd-limit-tracks")}</li>
                    <li>{move_tr!("audiocd-limit-sectors")}</li>
                </ul>
            </div>
        </div>
    }
}

const NIXOS_INPUT: &str = r#"inputs.kopuz.url = "github:temidaradev/kopuz";"#;

const NIXOS_CACHE: &str = r#"nix.settings = {
  substituters = [ "https://kopuz.cachix.org" ];
  trusted-public-keys = [ "kopuz.cachix.org-1:J2X3AnAYhKTJW5S3aCLoA1ckonQXVNZMQvhZA0YAufw=" ];
};

environment.systemPackages = [
  kopuz.packages.${pkgs.stdenv.hostPlatform.system}.default
];"#;

const HJEM_SETTINGS: &str = r#"hjem.users.alice.files.".config/kopuz/settings.toml".text = ''
  theme = "gruvbox"
  language = "en"
  crossfade_seconds = 3

  [equalizer]
  enabled = true
'';"#;

const ENV_OVERRIDES: &str = "KOPUZ_CONFIG_THEME=nord kopuz
KOPUZ_CONFIG_EQUALIZER__ENABLED=true kopuz";

/// Paths per platform: (what, Linux, macOS, Windows).
const FILE_ROWS: [(&str, &str, &str, &str); 4] = [
    (
        "settings-row-config",
        "~/.config/kopuz/",
        "~/Library/Application Support/moe.kopuz.kopuz/",
        r"%APPDATA%\kopuz\kopuz\config\",
    ),
    (
        "settings-row-covers",
        "~/.cache/kopuz/covers/",
        "~/Library/Caches/moe.kopuz.kopuz/covers/",
        r"%LOCALAPPDATA%\kopuz\kopuz\cache\covers\",
    ),
    (
        "settings-row-offline",
        "~/.cache/kopuz/offline_tracks/",
        "~/Library/Caches/moe.kopuz.kopuz/offline_tracks/",
        r"%LOCALAPPDATA%\kopuz\kopuz\cache\offline_tracks\",
    ),
    (
        "settings-row-logs",
        "~/.cache/kopuz/logs/",
        "~/Library/Caches/moe.kopuz.kopuz/logs/",
        r"%LOCALAPPDATA%\kopuz\kopuz\cache\logs\",
    ),
];

#[component]
fn FileTable() -> impl IntoView {
    view! {
        <dl class="guide-paths">
            {FILE_ROWS
                .iter()
                .map(|&(label, linux, macos, windows)| {
                    let label = match label {
                        "settings-row-config" => move_tr!("settings-row-config"),
                        "settings-row-covers" => move_tr!("settings-row-covers"),
                        "settings-row-offline" => move_tr!("settings-row-offline"),
                        _ => move_tr!("settings-row-logs"),
                    };
                    view! {
                        <div class="guide-path-row">
                            <dt>{label}</dt>
                            <dd><span class="guide-os">"Linux"</span><code>{linux}</code></dd>
                            <dd><span class="guide-os">"macOS"</span><code>{macos}</code></dd>
                            <dd><span class="guide-os">"Windows"</span><code>{windows}</code></dd>
                        </div>
                    }
                })
                .collect_view()}
        </dl>
    }
}

#[component]
fn SettingsGuide() -> impl IntoView {
    view! {
        <p class="lede">{move_tr!("settings-subtitle")}</p>
        <div class="guide-blocks">
            <div>
                <h2>{move_tr!("settings-where-title")}</h2>
                <p class="prose">{move_tr!("settings-where-desc")}</p>
                <FileTable/>
                <p class="prose guide-aside guide-after-list">{move_tr!("settings-reset-note")}</p>
            </div>
            <div>
                <h2>{move_tr!("settings-edit-title")}</h2>
                <p class="prose">{move_tr!("settings-edit-desc")}</p>
                <p class="prose guide-aside">{move_tr!("settings-upgrade-note")}</p>
            </div>
            <div>
                <h2>{move_tr!("settings-override-title")}</h2>
                <p class="prose">{move_tr!("settings-override-dropin")}</p>
                <p class="prose">{move_tr!("settings-override-env")}</p>
                <Snippet code=ENV_OVERRIDES/>
                <p class="prose">{move_tr!("settings-override-path")}</p>
            </div>
            <div>
                <h2>{move_tr!("settings-nixos-title")}</h2>
                <p class="prose">{move_tr!("settings-nixos-input")}</p>
                <Snippet code=NIXOS_INPUT/>
                <p class="prose">{move_tr!("settings-nixos-cache")}</p>
                <Snippet code=NIXOS_CACHE/>
            </div>
            <div>
                <h2>{move_tr!("settings-hjem-title")}</h2>
                <p class="prose">{move_tr!("settings-hjem-desc")}</p>
                <Snippet code=HJEM_SETTINGS/>
                <p class="prose">{move_tr!("settings-hjem-locked")}</p>
                <p class="prose guide-aside">{move_tr!("settings-hjem-note")}</p>
            </div>
            <div>
                <h2>{move_tr!("settings-debug-title")}</h2>
                <p class="prose">{move_tr!("settings-debug-desc")}</p>
            </div>
        </div>
    }
}

const LOG_ENV: &str = r#"# debug-level logs for one session
KOPUZ_DEBUG=1 kopuz

# pick the detail per module, using tracing's filter syntax
KOPUZ_LOG="info,kopuz=debug" kopuz"#;

#[component]
fn LogsGuide() -> impl IntoView {
    view! {
        <p class="lede">{move_tr!("logs-subtitle")}</p>
        <div class="guide-blocks">
            <div>
                <h2>{move_tr!("logs-crash-title")}</h2>
                <p class="prose">{move_tr!("logs-crash-desc")}</p>
            </div>
            <div>
                <h2>{move_tr!("logs-slow-title")}</h2>
                <ol class="guide-steps">
                    <li>{move_tr!("logs-slow-1")}</li>
                    <li>{move_tr!("logs-slow-2")}</li>
                    <li>{move_tr!("logs-slow-3")}</li>
                    <li>{move_tr!("logs-slow-4")}</li>
                </ol>
                <p class="prose guide-aside guide-after-list">{move_tr!("logs-slow-note")}</p>
            </div>
            <div>
                <h2>{move_tr!("logs-files-title")}</h2>
                <ul class="guide-list">
                    <li>
                        <span class="guide-step-lead"><code>"latest.log"</code></span>
                        {move_tr!("logs-file-latest")}
                    </li>
                    <li>
                        <span class="guide-step-lead"><code>"kopuz-<time>.log"</code></span>
                        {move_tr!("logs-file-old")}
                    </li>
                    <li>
                        <span class="guide-step-lead"><code>"crash-<time>.txt"</code></span>
                        {move_tr!("logs-file-crash")}
                    </li>
                    <li>
                        <span class="guide-step-lead"><code>"kopuz-trace.json"</code></span>
                        {move_tr!("logs-file-trace")}
                    </li>
                </ul>
                <p class="prose guide-after-list">{move_tr!("logs-where-desc")}</p>
                <ul class="guide-list guide-list-plain">
                    <li><span class="guide-os">"Linux"</span><code>"~/.cache/kopuz/logs/"</code></li>
                    <li><span class="guide-os">"macOS"</span><code>"~/Library/Caches/moe.kopuz.kopuz/logs/"</code></li>
                    <li><span class="guide-os">"Windows"</span><code>r"%LOCALAPPDATA%\kopuz\kopuz\cache\logs\"</code></li>
                </ul>
            </div>
            <div>
                <h2>{move_tr!("logs-env-title")}</h2>
                <p class="prose">{move_tr!("logs-env-desc")}</p>
                <Snippet code=LOG_ENV/>
            </div>
            <div>
                <h2>{move_tr!("logs-report-title")}</h2>
                <p class="prose">{move_tr!("logs-report-desc")}</p>
                <OutLink href="https://github.com/Kopuz-org/kopuz/issues/new">
                    {move_tr!("logs-report-link")}
                </OutLink>
            </div>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::GUIDES;

    #[test]
    fn sitemap_lists_every_guide() {
        let sitemap = include_str!("../public/sitemap.xml");
        for guide in &GUIDES {
            assert!(
                sitemap.contains(&format!("<loc>{}</loc>", guide.canonical)),
                "{} missing from public/sitemap.xml",
                guide.slug
            );
        }
    }
}
