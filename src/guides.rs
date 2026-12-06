use leptos::prelude::*;
use leptos_fluent::move_tr;

use crate::download::Snippet;
use crate::icons::Icon;
use crate::shell::internal_href;

/// Which heading a guide sits under on the index and in the side menu.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum GuideGroup {
    General,
    Sources,
}

/// One row of the guides index and one `/guides/:service` page.
pub struct Guide {
    pub slug: &'static str,
    pub name: &'static str,
    pub canonical: &'static str,
    pub group: GuideGroup,
    /// Kept stable so links to `/guides#spotify` from the old single page
    /// still land on the right row.
    pub anchor: &'static str,
    pub icon: &'static str,
}

const fn guide(
    slug: &'static str,
    name: &'static str,
    canonical: &'static str,
    group: GuideGroup,
    anchor: &'static str,
    icon: &'static str,
) -> Guide {
    Guide {
        slug,
        name,
        canonical,
        group,
        anchor,
        icon,
    }
}

use GuideGroup::{General, Sources};

pub static GUIDES: [Guide; 14] = [
    guide(
        "getting-started",
        "Getting started",
        "https://kopuz.moe/guides/getting-started",
        General,
        "getting-started",
        "compass",
    ),
    guide(
        "themes",
        "Themes and colors",
        "https://kopuz.moe/guides/themes",
        General,
        "themes",
        "sun",
    ),
    guide(
        "plugins",
        "Plugins",
        "https://kopuz.moe/guides/plugins",
        General,
        "plugins",
        "puzzle",
    ),
    guide(
        "command-line",
        "Command line",
        "https://kopuz.moe/guides/command-line",
        General,
        "command-line",
        "terminal",
    ),
    guide(
        "settings",
        "Settings and files",
        "https://kopuz.moe/guides/settings",
        General,
        "settings",
        "folder",
    ),
    guide(
        "logs",
        "Logs and bug reports",
        "https://kopuz.moe/guides/logs",
        General,
        "logs",
        "info",
    ),
    guide(
        "nextcloud",
        "Nextcloud",
        "https://kopuz.moe/guides/nextcloud",
        Sources,
        "nextcloud",
        "nextcloud",
    ),
    guide(
        "smb",
        "SMB and NAS",
        "https://kopuz.moe/guides/smb",
        Sources,
        "smb",
        "hard-drive",
    ),
    guide(
        "youtube-music",
        "YouTube Music",
        "https://kopuz.moe/guides/youtube-music",
        Sources,
        "ytmusic",
        "youtube-music",
    ),
    guide(
        "apple-music",
        "Apple Music",
        "https://kopuz.moe/guides/apple-music",
        Sources,
        "applemusic",
        "apple-music",
    ),
    guide(
        "soundcloud",
        "SoundCloud",
        "https://kopuz.moe/guides/soundcloud",
        Sources,
        "soundcloud",
        "soundcloud",
    ),
    guide(
        "spotify",
        "Spotify",
        "https://kopuz.moe/guides/spotify",
        Sources,
        "spotify",
        "spotify",
    ),
    guide(
        "clippsly",
        "Clippsly",
        "https://kopuz.moe/guides/clippsly",
        Sources,
        "clippsly",
        "cloud",
    ),
    guide(
        "audio-cds",
        "Audio CDs",
        "https://kopuz.moe/guides/audio-cds",
        Sources,
        "audio-cds",
        "disc",
    ),
];

pub fn guide_by_slug(slug: &str) -> Option<&'static Guide> {
    GUIDES.iter().find(|guide| guide.slug == slug)
}

fn guide_href(slug: &str) -> String {
    internal_href(&format!("/guides/{slug}"))
}

fn group_title(group: GuideGroup) -> Signal<String> {
    match group {
        General => move_tr!("guides-group-general"),
        Sources => move_tr!("guides-group-sources"),
    }
}

fn guides_in(group: GuideGroup) -> impl Iterator<Item = &'static Guide> {
    GUIDES.iter().filter(move |guide| guide.group == group)
}

pub(crate) fn guide_description(slug: &str) -> Signal<String> {
    match slug {
        "getting-started" => move_tr!("guide-start-meta-desc"),
        "themes" => move_tr!("guide-themes-meta-desc"),
        "plugins" => move_tr!("guide-plugins-meta-desc"),
        "command-line" => move_tr!("guide-cli-meta-desc"),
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
        "getting-started" => move_tr!("guide-start-summary"),
        "themes" => move_tr!("guide-themes-summary"),
        "plugins" => move_tr!("guide-plugins-summary"),
        "command-line" => move_tr!("guide-cli-summary"),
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

/// The guides index, one list per group.
#[component]
pub fn GuideIndex() -> impl IntoView {
    view! {
        {[General, Sources]
            .into_iter()
            .map(|group| {
                view! {
                    <h2 class="guide-group-title">{group_title(group)}</h2>
                    <ul class="guide-index">
                        {guides_in(group)
                            .map(|guide| {
                                view! {
                                    <li id=guide.anchor>
                                        <a href=guide_href(guide.slug)>
                                            <Icon name=guide.icon size=20/>
                                            <span class="guide-index-copy">
                                                <span class="guide-index-name">{guide.name}</span>
                                                <span class="guide-index-desc">{guide_summary(guide.slug)}</span>
                                            </span>
                                            <Icon name="chevron-right" size=16 class="guide-index-go"/>
                                        </a>
                                    </li>
                                }
                            })
                            .collect_view()}
                    </ul>
                }
            })
            .collect_view()}
    }
}

#[component]
fn GuideSide(current: &'static str) -> impl IntoView {
    view! {
        <nav class="guide-side" aria-label=move_tr!("guides-title")>
            {[General, Sources]
                .into_iter()
                .map(|group| {
                    view! {
                        <span class="guide-side-group">{group_title(group)}</span>
                        {guides_in(group)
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
                        "getting-started" => view! { <GettingStartedGuide/> }.into_any(),
                        "themes" => view! { <ThemesGuide/> }.into_any(),
                        "plugins" => view! { <PluginsGuide/> }.into_any(),
                        "command-line" => view! { <CommandLineGuide/> }.into_any(),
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

/// A link to another guide on this site.
#[component]
fn GuideLink(slug: &'static str, children: Children) -> impl IntoView {
    view! { <a class="text-link" href=guide_href(slug)>{children()}</a> }
}

#[component]
fn GettingStartedGuide() -> impl IntoView {
    view! {
        <p class="lede">{move_tr!("start-subtitle")}</p>
        <div class="guide-blocks">
            <div>
                <h2>{move_tr!("start-apps-title")}</h2>
                <p class="prose">{move_tr!("start-apps-desc")}</p>
                <p class="prose">{move_tr!("start-apps-daemon")}</p>
                <a class="text-link guide-link" href=internal_href("/download")>
                    {move_tr!("start-apps-download")}
                </a>
            </div>
            <div>
                <h2>{move_tr!("start-music-title")}</h2>
                <ol class="guide-steps">
                    <li>{move_tr!("start-music-1")}</li>
                    <li>{move_tr!("start-music-2")}</li>
                    <li>{move_tr!("start-music-3")}</li>
                </ol>
                <p class="prose guide-aside guide-after-list">{move_tr!("start-music-note")}</p>
            </div>
            <div>
                <h2>{move_tr!("start-sources-title")}</h2>
                <p class="prose">{move_tr!("start-sources-desc")}</p>
                <ul class="guide-list">
                    <li>
                        <span class="guide-step-lead">{move_tr!("start-sources-files-lead")}</span>
                        {move_tr!("start-sources-files")}" "
                        <GuideLink slug="smb">{move_tr!("start-sources-smb-link")}</GuideLink>
                    </li>
                    <li>
                        <span class="guide-step-lead">{move_tr!("start-sources-server-lead")}</span>
                        {move_tr!("start-sources-server")}" "
                        <GuideLink slug="nextcloud">{move_tr!("start-sources-nextcloud-link")}</GuideLink>
                    </li>
                    <li>
                        <span class="guide-step-lead">{move_tr!("start-sources-streaming-lead")}</span>
                        {move_tr!("start-sources-streaming")}
                    </li>
                    <li>
                        <span class="guide-step-lead">{move_tr!("start-sources-cd-lead")}</span>
                        {move_tr!("start-sources-cd")}" "
                        <GuideLink slug="audio-cds">{move_tr!("start-sources-cd-link")}</GuideLink>
                    </li>
                </ul>
            </div>
            <div>
                <h2>{move_tr!("start-switch-title")}</h2>
                <p class="prose">{move_tr!("start-switch-desc")}</p>
            </div>
            <div>
                <h2>{move_tr!("start-yours-title")}</h2>
                <p class="prose">{move_tr!("start-yours-desc")}</p>
                <GuideLink slug="themes">{move_tr!("start-yours-link")}</GuideLink>
            </div>
            <div>
                <h2>{move_tr!("start-updates-title")}</h2>
                <p class="prose">{move_tr!("start-updates-desc")}</p>
                <p class="prose">{move_tr!("start-updates-nightly")}</p>
            </div>
            <div>
                <h2>{move_tr!("start-help-title")}</h2>
                <p class="prose">{move_tr!("start-help-desc")}</p>
                <GuideLink slug="logs">{move_tr!("start-help-link")}</GuideLink>
            </div>
        </div>
    }
}

const MATUGEN_TEMPLATE: &str = r#"{
  "bg":             "{{colors.surface.default.hex}}",
  "text":           "{{colors.on_surface.default.hex}}",
  "text-muted":     "{{colors.on_surface_variant.default.hex}}",
  "surface":        "{{colors.outline.default.hex}}",
  "progress":       "{{colors.primary.default.hex}}",
  "accent-soft":    "{{colors.primary_fixed_dim.default.hex}}",
  "accent":         "{{colors.primary.default.hex}}",
  "accent-alt":     "{{colors.tertiary.default.hex}}",
  "accent-deep":    "{{colors.primary_container.default.hex}}",
  "highlight":      "{{colors.secondary.default.hex}}",
  "highlight-dark": "{{colors.secondary_container.default.hex}}",
  "danger":         "{{colors.error.default.hex}}",
  "raised":         "{{colors.surface_container.default.hex}}"
}"#;

const MATUGEN_CONFIG: &str = r#"[templates.kopuz]
input_path = "~/.config/matugen/templates/kopuz.json"
output_path = "~/.config/kopuz/matugen.json""#;

#[component]
fn ThemesGuide() -> impl IntoView {
    view! {
        <p class="lede">{move_tr!("themes-subtitle")}</p>
        <div class="guide-blocks">
            <div>
                <h2>{move_tr!("themes-builtin-title")}</h2>
                <p class="prose">{move_tr!("themes-builtin-desc")}</p>
                <p class="prose">{move_tr!("themes-builtin-albumart")}</p>
            </div>
            <div>
                <h2>{move_tr!("themes-custom-title")}</h2>
                <p class="prose">{move_tr!("themes-custom-desc")}</p>
            </div>
            <div>
                <h2>{move_tr!("themes-live-title")}</h2>
                <p class="prose">{move_tr!("themes-live-desc")}</p>
            </div>
            <div>
                <h2>{move_tr!("themes-pywal-title")}</h2>
                <p class="prose">{move_tr!("themes-pywal-desc")}</p>
                <Snippet code="wal -i ~/wallpapers/whatever.png"/>
            </div>
            <div>
                <h2>{move_tr!("themes-matugen-title")}</h2>
                <p class="prose">{move_tr!("themes-matugen-template")}</p>
                <Snippet code=MATUGEN_TEMPLATE/>
                <p class="prose">{move_tr!("themes-matugen-config")}</p>
                <Snippet code=MATUGEN_CONFIG/>
                <p class="prose guide-aside">{move_tr!("themes-matugen-note")}</p>
            </div>
            <div>
                <h2>{move_tr!("themes-palette-title")}</h2>
                <p class="prose">{move_tr!("themes-palette-desc")}</p>
                <ul class="guide-list">
                    <li>{move_tr!("themes-palette-partial")}</li>
                    <li>{move_tr!("themes-palette-any")}</li>
                    <li>{move_tr!("themes-palette-poll")}</li>
                </ul>
            </div>
            <div>
                <h2>{move_tr!("themes-config-title")}</h2>
                <p class="prose">{move_tr!("themes-config-desc")}</p>
                <Snippet code="KOPUZ_CONFIG_THEME=catppuccin kopuz"/>
                <GuideLink slug="settings">{move_tr!("themes-config-link")}</GuideLink>
            </div>
        </div>
    }
}

const PLUGIN_TREE: &str = "plugins/
  internet-archive/
    kopuz-plugin.toml
    plugin.wasm";

#[component]
fn PluginsGuide() -> impl IntoView {
    view! {
        <p class="lede">{move_tr!("plugins-subtitle")}</p>
        <div class="guide-blocks">
            <div>
                <h2>{move_tr!("plugins-kinds-title")}</h2>
                <ul class="guide-list">
                    <li>
                        <span class="guide-step-lead">{move_tr!("plugins-kind-sandboxed-lead")}</span>
                        {move_tr!("plugins-kind-sandboxed")}
                    </li>
                    <li>
                        <span class="guide-step-lead">{move_tr!("plugins-kind-native-lead")}</span>
                        {move_tr!("plugins-kind-native")}
                    </li>
                    <li>
                        <span class="guide-step-lead">{move_tr!("plugins-kind-community-lead")}</span>
                        {move_tr!("plugins-kind-community")}
                    </li>
                </ul>
            </div>
            <div>
                <h2>{move_tr!("plugins-install-title")}</h2>
                <ol class="guide-steps">
                    <li>{move_tr!("plugins-install-1")}</li>
                    <li>{move_tr!("plugins-install-2")}</li>
                    <li>{move_tr!("plugins-install-3")}</li>
                </ol>
                <p class="prose guide-aside guide-after-list">{move_tr!("plugins-install-note")}</p>
            </div>
            <div>
                <h2>{move_tr!("plugins-safe-title")}</h2>
                <p class="prose">{move_tr!("plugins-safe-desc")}</p>
                <p class="prose">{move_tr!("plugins-safe-updates")}</p>
            </div>
            <div>
                <h2>{move_tr!("plugins-hand-title")}</h2>
                <p class="prose">{move_tr!("plugins-hand-desc")}</p>
                <Snippet code=PLUGIN_TREE/>
                <p class="prose">{move_tr!("plugins-hand-replace")}</p>
                <p class="prose">{move_tr!("plugins-hand-reload")}</p>
            </div>
            <div>
                <h2>{move_tr!("plugins-system-title")}</h2>
                <p class="prose">{move_tr!("plugins-system-desc")}</p>
            </div>
            <div>
                <h2>{move_tr!("plugins-write-title")}</h2>
                <p class="prose">{move_tr!("plugins-write-desc")}</p>
                <OutLink href="https://github.com/Kopuz-org/kopuz/blob/master/docs/plugins.md">
                    {move_tr!("plugins-write-link")}
                </OutLink>
            </div>
        </div>
    }
}

const CLI_PLAYBACK: &str = r#"kopuzctl status
kopuzctl search "artist or title" --limit 20
kopuzctl play TRACK_KEY
kopuzctl pause
kopuzctl next
kopuzctl seek 90
kopuzctl volume 65
kopuzctl speed 1.25
kopuzctl queue --limit 50"#;

const CLI_SOURCES: &str = r#"kopuzctl services jellyfin
kopuzctl source add jellyfin --name Home --url https://music.example --activate
kopuzctl source login SOURCE_ID --username alice
kopuzctl source add folders --name Music --field 'directories=["/home/alice/Music"]'
kopuzctl source list"#;

const CLI_JOBS: &str = "kopuzctl jobs start scan
kopuzctl jobs
kopuzctl --json status";

const CLI_CONNECT: &str = "kopuzctl --socket /path/to/kopuzd.sock status
kopuzctl --address 127.0.0.1:7770 status";

const CLI_SYSTEMD: &str = "systemctl --user daemon-reload
systemctl --user enable --now kopuzd.service
journalctl --user -u kopuzd.service -f";

#[component]
fn CommandLineGuide() -> impl IntoView {
    view! {
        <p class="lede">{move_tr!("cli-subtitle")}</p>
        <div class="guide-blocks">
            <div>
                <h2>{move_tr!("cli-how-title")}</h2>
                <p class="prose">{move_tr!("cli-how-desc")}</p>
                <p class="prose guide-aside">{move_tr!("cli-how-versions")}</p>
            </div>
            <div>
                <h2>{move_tr!("cli-play-title")}</h2>
                <Snippet code=CLI_PLAYBACK/>
                <p class="prose">{move_tr!("cli-play-desc")}</p>
            </div>
            <div>
                <h2>{move_tr!("cli-sources-title")}</h2>
                <p class="prose">{move_tr!("cli-sources-desc")}</p>
                <Snippet code=CLI_SOURCES/>
                <p class="prose">{move_tr!("cli-sources-secrets")}</p>
            </div>
            <div>
                <h2>{move_tr!("cli-scripts-title")}</h2>
                <Snippet code=CLI_JOBS/>
                <p class="prose">{move_tr!("cli-scripts-desc")}</p>
            </div>
            <div>
                <h2>{move_tr!("cli-connect-title")}</h2>
                <p class="prose">{move_tr!("cli-connect-desc")}</p>
                <Snippet code=CLI_CONNECT/>
                <p class="prose guide-aside">{move_tr!("cli-connect-tcp")}</p>
            </div>
            <div>
                <h2>{move_tr!("cli-systemd-title")}</h2>
                <p class="prose">{move_tr!("cli-systemd-desc")}</p>
                <Snippet code=CLI_SYSTEMD/>
                <p class="prose guide-aside">{move_tr!("cli-systemd-note")}</p>
            </div>
            <div>
                <h2>{move_tr!("cli-api-title")}</h2>
                <p class="prose">{move_tr!("cli-api-desc")}</p>
                <OutLink href="https://github.com/Kopuz-org/kopuz/blob/master/docs/api.md">
                    {move_tr!("cli-api-link")}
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
