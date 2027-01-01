use leptos::prelude::*;
use leptos_fluent::move_tr;

use crate::icons::Icon;
use crate::releases::{use_latest_release, ReleaseAsset};

const RELEASES: &str = "https://github.com/Kopuz-org/kopuz/releases/latest";
const ALL_RELEASES: &str = "https://github.com/Kopuz-org/kopuz/releases";
const NIGHTLY_RELEASES: &str =
    "https://github.com/Kopuz-org/kopuz/releases?q=nightly&expanded=true";
const FLATHUB: &str = "https://flathub.org/apps/moe.kopuz.kopuz";
const GOOGLE_PLAY: &str = "https://play.google.com/store/apps/details?id=moe.kopuz.kopuz";

/// Tab order. The first is selected until the page script picks the visitor's.
const ORDER: [&str; 4] = ["linux", "macos", "windows", "android"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum AssetMatcher {
    LinuxAppImage,
    LinuxQtAppImage,
    LinuxDebX64,
    LinuxDebArm64,
    LinuxRpmX64,
    LinuxRpmArm64,
    MacGpuiDmg,
    MacSwiftUiDmg,
    MacQtDmg,
    WinWinUiX64,
    WinWinUiArm64,
    WinGpuiExe,
    WinGpuiMsi,
    AndroidApk,
}

impl AssetMatcher {
    fn matches(self, name: &str) -> bool {
        let lower = name.to_ascii_lowercase();
        if lower.contains("legacy") {
            return false;
        }
        let arm = lower.contains("arm64") || lower.contains("aarch64");
        let qt = lower.contains("-qt_") || lower.contains("-qt-");
        match self {
            Self::LinuxAppImage => lower.ends_with(".appimage") && !qt && !arm,
            Self::LinuxQtAppImage => lower.ends_with(".appimage") && qt && !arm,
            Self::LinuxDebX64 => lower.ends_with(".deb") && !arm,
            Self::LinuxDebArm64 => lower.ends_with(".deb") && arm,
            Self::LinuxRpmX64 => lower.ends_with(".rpm") && !arm,
            Self::LinuxRpmArm64 => lower.ends_with(".rpm") && arm,
            Self::MacGpuiDmg => lower.ends_with(".dmg") && !lower.contains("swiftui") && !qt,
            Self::MacSwiftUiDmg => lower.ends_with(".dmg") && lower.contains("swiftui"),
            Self::MacQtDmg => lower.ends_with(".dmg") && qt,
            Self::WinWinUiX64 => lower.ends_with(".exe") && lower.contains("winui") && !arm,
            Self::WinWinUiArm64 => lower.ends_with(".exe") && lower.contains("winui") && arm,
            Self::WinGpuiExe => lower.ends_with(".exe") && !lower.contains("winui"),
            Self::WinGpuiMsi => lower.ends_with(".msi"),
            Self::AndroidApk => lower.ends_with(".apk"),
        }
    }

    fn label(self) -> Signal<String> {
        match self {
            Self::LinuxAppImage => move_tr!("dl-file-appimage"),
            Self::LinuxQtAppImage => move_tr!("dl-file-qt-linux"),
            Self::LinuxDebX64 | Self::LinuxDebArm64 => move_tr!("dl-file-deb"),
            Self::LinuxRpmX64 | Self::LinuxRpmArm64 => move_tr!("dl-file-rpm"),
            Self::MacGpuiDmg => move_tr!("dl-file-dmg"),
            Self::MacSwiftUiDmg => move_tr!("dl-file-swiftui"),
            Self::MacQtDmg => move_tr!("dl-file-qt-macos"),
            Self::WinWinUiX64 => move_tr!("dl-file-exe"),
            Self::WinWinUiArm64 => move_tr!("dl-file-win-arm"),
            Self::WinGpuiExe => move_tr!("dl-file-win-classic"),
            Self::WinGpuiMsi => move_tr!("dl-file-win-classic-msi"),
            Self::AndroidApk => move_tr!("dl-file-apk"),
        }
    }

    /// Processor note for formats published once per architecture.
    fn arch(self) -> Option<&'static str> {
        match self {
            Self::LinuxAppImage | Self::LinuxQtAppImage | Self::LinuxDebX64 | Self::LinuxRpmX64 => {
                Some("x86_64")
            }
            Self::LinuxDebArm64 | Self::LinuxRpmArm64 => Some("ARM64"),
            _ => None,
        }
    }

    /// Experimental builds published on nightly before their first stable release.
    fn accepts_nightly(self) -> bool {
        matches!(self, Self::LinuxQtAppImage | Self::MacQtDmg)
    }
}

/// The one download a platform leads with.
enum Primary {
    Store(&'static str),
    File(AssetMatcher),
}

pub(crate) struct Platform {
    pub(crate) id: &'static str,
    pub(crate) name_key: &'static str,
    name: &'static str,
    primary: Primary,
    others: &'static [AssetMatcher],
}

pub(crate) const PLATFORMS: &[Platform] = &[
    Platform {
        id: "linux",
        name_key: "platforms-linux",
        name: "Linux",
        primary: Primary::Store(FLATHUB),
        others: &[
            AssetMatcher::LinuxAppImage,
            AssetMatcher::LinuxQtAppImage,
            AssetMatcher::LinuxDebX64,
            AssetMatcher::LinuxDebArm64,
            AssetMatcher::LinuxRpmX64,
            AssetMatcher::LinuxRpmArm64,
        ],
    },
    Platform {
        id: "macos",
        name_key: "platforms-macos",
        name: "macOS",
        primary: Primary::File(AssetMatcher::MacGpuiDmg),
        others: &[AssetMatcher::MacSwiftUiDmg, AssetMatcher::MacQtDmg],
    },
    Platform {
        id: "windows",
        name_key: "platforms-windows",
        name: "Windows",
        primary: Primary::File(AssetMatcher::WinWinUiX64),
        others: &[
            AssetMatcher::WinWinUiArm64,
            AssetMatcher::WinGpuiExe,
            AssetMatcher::WinGpuiMsi,
        ],
    },
    Platform {
        id: "android",
        name_key: "platforms-android",
        name: "Android",
        primary: Primary::Store(GOOGLE_PLAY),
        others: &[AssetMatcher::AndroidApk],
    },
];

fn find_asset(matcher: AssetMatcher, assets: &[ReleaseAsset]) -> Option<&ReleaseAsset> {
    assets.iter().find(|asset| matcher.matches(&asset.name))
}

fn resolve_asset<'a>(
    matcher: AssetMatcher,
    assets: &'a [ReleaseAsset],
    nightly_assets: &'a [ReleaseAsset],
) -> Option<(&'a ReleaseAsset, bool)> {
    if let Some(asset) = find_asset(matcher, assets) {
        return Some((asset, false));
    }
    if matcher.accepts_nightly() {
        return find_asset(matcher, nightly_assets).map(|asset| (asset, true));
    }
    None
}

fn requirement(id: &str) -> Signal<String> {
    match id {
        "linux" => move_tr!("dl-req-linux"),
        "macos" => move_tr!("dl-req-macos"),
        "windows" => move_tr!("dl-req-windows"),
        _ => move_tr!("dl-req-android"),
    }
}

fn steps(id: &str) -> Vec<Signal<String>> {
    match id {
        "linux" => vec![
            move_tr!("dl-linux-step-1"),
            move_tr!("dl-linux-step-2"),
            move_tr!("dl-linux-step-3"),
        ],
        "macos" => vec![
            move_tr!("dl-step-open-file"),
            move_tr!("dl-macos-step-2"),
            move_tr!("dl-macos-step-3"),
        ],
        "windows" => vec![
            move_tr!("dl-step-open-file"),
            move_tr!("dl-windows-step-2"),
            move_tr!("dl-windows-step-3"),
        ],
        _ => vec![move_tr!("dl-android-step-1"), move_tr!("dl-android-step-2")],
    }
}

/// Title and answer for the snag a first install most often hits.
fn help(id: &str) -> Option<(Signal<String>, Signal<String>)> {
    match id {
        "linux" => Some((move_tr!("dl-linux-help-title"), move_tr!("dl-linux-help"))),
        "macos" => Some((move_tr!("dl-macos-help-title"), move_tr!("dl-macos-help"))),
        "windows" => Some((
            move_tr!("dl-windows-help-title"),
            move_tr!("dl-windows-help"),
        )),
        _ => None,
    }
}

/// The hero's download button opens this instead of leaving the page.
#[component]
pub(crate) fn DownloadDialog() -> impl IntoView {
    view! {
        <dialog class="dl-dialog" aria-labelledby="dl-dialog-title" tabindex="-1" data-download-dialog>
            <div class="dl-dialog-head">
                <h2 id="dl-dialog-title">{move_tr!("platforms-title")}</h2>
                <button
                    type="button"
                    class="btn btn-ghost btn-icon"
                    aria-label=move_tr!("dl-dialog-close")
                    data-close-dialog
                >
                    <Icon name="x" size=16/>
                </button>
            </div>
            <Installers group="dl-os-dialog"/>
        </dialog>
    }
}

/// One tab per platform (pure-CSS radio tabs so it works before hydration),
/// leading with a single download and its install steps.
/// `group` names the radio set, so two pickers on one page stay independent.
#[component]
pub(crate) fn Installers(group: &'static str) -> impl IntoView {
    let release = use_latest_release();

    view! {
        <Transition fallback=move || view! {
            <InstallerTabs
                group
                version=String::new()
                assets=Vec::new()
                nightly_assets=Vec::new()
            />
        }>
            {move || {
                let (version, assets, nightly_assets) = release
                    .get()
                    .map(|release| {
                        (
                            release.version().to_string(),
                            release.assets,
                            release.nightly_assets,
                        )
                    })
                    .unwrap_or_default();
                view! { <InstallerTabs group version assets nightly_assets/> }
            }}
        </Transition>
    }
}

#[component]
fn InstallerTabs(
    group: &'static str,
    version: String,
    assets: Vec<ReleaseAsset>,
    nightly_assets: Vec<ReleaseAsset>,
) -> impl IntoView {
    view! {
        <div class="dl-picker" data-os-picker>
            <div class="dl-tabs" role="radiogroup" aria-label=move_tr!("platforms-title")>
                {ORDER.into_iter().map(|id| view! {
                    <label class="dl-tab" data-os-tab=id>
                        <input type="radio" name=group value=id checked=id == ORDER[0]/>
                        <span>{platform_text(platform(id).name_key)}</span>
                    </label>
                }).collect_view()}
            </div>
            {ORDER.into_iter().map(|id| view! {
                <PlatformPanel
                    entry=platform(id)
                    version=version.clone()
                    assets=assets.clone()
                    nightly_assets=nightly_assets.clone()
                />
            }).collect_view()}
        </div>
    }
}

#[component]
fn PlatformPanel(
    entry: &'static Platform,
    version: String,
    assets: Vec<ReleaseAsset>,
    nightly_assets: Vec<ReleaseAsset>,
) -> impl IntoView {
    let id = entry.id;
    let button = match entry.primary {
        Primary::Store(href) => view! {
            <a class="btn btn-primary dl-get" href=href target="_blank" rel="noopener noreferrer">
                <span>
                    {if id == "android" {
                        move_tr!("install-android-play")
                    } else {
                        move_tr!("dl-get-flathub")
                    }}
                </span>
                <Icon name="arrow-up-right" size=16/>
            </a>
        }
        .into_any(),
        Primary::File(matcher) => {
            let asset = find_asset(matcher, &assets);
            let href = asset.map_or_else(|| RELEASES.to_string(), |asset| asset.url.clone());
            view! {
                <a class="btn btn-primary dl-get" href=href title=asset.map(|asset| asset.name.clone())>
                    <Icon name="download" size=16/>
                    <span>{move_tr!("hero-cta-download-for")}" "{entry.name}</span>
                </a>
            }
            .into_any()
        }
    };
    let shown_version = (matches!(entry.primary, Primary::File(_)) && !version.is_empty())
        .then(|| view! { <span class="tabular">"v"{version}</span> });
    let others = entry
        .others
        .iter()
        .filter_map(|&matcher| {
            if let Some((asset, is_nightly)) = resolve_asset(matcher, &assets, &nightly_assets) {
                Some((
                    matcher,
                    asset.url.clone(),
                    Some(asset.name.clone()),
                    is_nightly,
                ))
            } else if matcher.accepts_nightly() {
                Some((matcher, NIGHTLY_RELEASES.to_string(), None, true))
            } else {
                None
            }
        })
        .map(|(matcher, href, title, is_nightly)| {
            let note = match (matcher.arch(), is_nightly) {
                (Some(arch), true) => Some(format!("{arch} · Nightly")),
                (Some(arch), false) => Some(arch.to_string()),
                (None, true) => Some("Nightly".to_string()),
                (None, false) => None,
            };
            view! {
                <li>
                    <a class="dl-alt" href=href title=title>
                        {matcher.label()}
                    </a>
                    {note.map(|note| view! { <span class="dl-arch">{note}</span> })}
                </li>
            }
        })
        .collect_view();

    view! {
        <div class="dl-panel" data-os=id>
            <div class="dl-main">
                {button}
                <p class="dl-meta">{shown_version}<span>{requirement(id)}</span></p>
            </div>
            <h3 class="dl-steps-title">{move_tr!("dl-steps-title")}</h3>
            <ol class="dl-steps">
                {steps(id).into_iter().map(|step| view! { <li>{step}</li> }).collect_view()}
            </ol>
            {help(id).map(|(title, answer)| view! {
                <div class="dl-help">
                    <strong>{title}</strong>
                    <p>{answer}</p>
                </div>
            })}
            <details class="dl-others">
                <summary>
                    {move_tr!("dl-others")}
                    <Icon name="chevron-down" size=16 class="dl-chevron"/>
                </summary>
                <ul>
                    {others}
                    <li>
                        <a class="dl-alt" href=ALL_RELEASES target="_blank" rel="noopener noreferrer">
                            {move_tr!("dl-all-releases")}
                        </a>
                    </li>
                </ul>
            </details>
        </div>
    }
}

pub(crate) fn platform(id: &str) -> &'static Platform {
    PLATFORMS
        .iter()
        .find(|entry| entry.id == id)
        .expect("platform id is a compile-time constant from PLATFORMS")
}

pub(crate) fn platform_text(key: &'static str) -> Signal<String> {
    match key {
        "platforms-windows" => move_tr!("platforms-windows"),
        "platforms-macos" => move_tr!("platforms-macos"),
        "platforms-macos-note" => move_tr!("platforms-macos-note"),
        "platforms-linux" => move_tr!("platforms-linux"),
        "platforms-android" => move_tr!("platforms-android"),
        "platforms-android-note" => move_tr!("platforms-android-note"),
        _ => Signal::derive(String::new),
    }
}

#[component]
pub(crate) fn Platforms() -> impl IntoView {
    view! {
        <section class="sec dl-head" id="downloads" data-title=move_tr!("chapter-download")>
            <div class="wrap">
                <h1>{move_tr!("platforms-title")}</h1>
                <Installers group="dl-os"/>
            </div>
        </section>
    }
}

#[component]
pub(crate) fn Snippet(code: &'static str) -> impl IntoView {
    view! {
        <div class="snip">
            <pre><code>{code}</code></pre>
            <button
                type="button"
                class="snip-copy"
                data-copy=code
                data-copied-label=move_tr!("copied")
            >{move_tr!("copy")}</button>
        </div>
    }
}

#[component]
pub(crate) fn Install() -> impl IntoView {
    view! {
        <section class="sec install-sec" id="install" data-title=move_tr!("chapter-install")>
            <div class="wrap">
                <h2>{move_tr!("install-other-title")}</h2>
                <div class="install-grid">
                    <div class="install-card">
                        <h3>{move_tr!("install-nix-title")}</h3>
                        <Snippet code="nix run github:Kopuz-org/kopuz"/>
                        <p class="install-note">{move_tr!("install-nix-qt")}</p>
                        <Snippet code="nix run github:Kopuz-org/kopuz#kopuz-qt"/>
                        <p class="install-note">{move_tr!("install-nix-note")}</p>
                    </div>
                    <div class="install-card">
                        <h3>{move_tr!("install-aur-title")}</h3>
                        <Snippet code="yay -S kopuz-bin"/>
                    </div>
                    <div class="install-card">
                        <h3>{move_tr!("install-flatpak-title")}</h3>
                        <Snippet code="flatpak install flathub moe.kopuz.kopuz"/>
                    </div>
                    <div class="install-card">
                        <h3>{move_tr!("install-macos-title")}</h3>
                        <Snippet code="brew install --cask --no-quarantine kopuz-org/tap/kopuz"/>
                        <p class="install-note">
                            {move_tr!("install-macos-gatekeeper")}" "
                            <code>"xattr -d com.apple.quarantine /Applications/Kopuz.app"</code>
                        </p>
                    </div>
                </div>
                <p class="install-source-line">
                    <a
                        class="text-link"
                        href="https://github.com/Kopuz-org/kopuz/wiki/Building-from-Source"
                        target="_blank"
                        rel="noopener noreferrer"
                    >
                        {move_tr!("install-source-link")}
                        <Icon name="arrow-up-right" size=14/>
                    </a>
                </p>
            </div>
        </section>
    }
}

#[component]
pub(crate) fn Requirements() -> impl IntoView {
    let guides_href = crate::shell::internal_href("/guides");
    view! {
        <section class="sec req-sec" id="requirements" data-title=move_tr!("chapter-requirements")>
            <div class="wrap">
                <div class="req-head">
                    <h2>{move_tr!("requirements-title")}</h2>
                    <a class="text-link" href=guides_href>
                        {move_tr!("guides-title")}
                        <Icon name="arrow-up-right" size=14/>
                    </a>
                </div>
                <dl class="req-list">
                    <div class="req-row">
                        <dt>"Android"</dt>
                        <dd>{move_tr!("req-android")}</dd>
                    </div>
                    <div class="req-row">
                        <dt>"Linux"</dt>
                        <dd>{move_tr!("req-appimage")}</dd>
                    </div>
                    <div class="req-row">
                        <dt>"Spotify"</dt>
                        <dd>{move_tr!("req-spotify")}</dd>
                    </div>
                    <div class="req-row">
                        <dt>"Apple Music"</dt>
                        <dd>{move_tr!("req-applemusic")}</dd>
                    </div>
                    <div class="req-row">
                        <dt>"Nextcloud"</dt>
                        <dd>{move_tr!("req-nextcloud")}</dd>
                    </div>
                </dl>
            </div>
        </section>
    }
}

#[cfg(test)]
mod download_tests {
    use super::*;

    fn asset(name: &str) -> ReleaseAsset {
        ReleaseAsset {
            name: name.to_string(),
            url: format!("https://example.com/{name}"),
        }
    }

    /// The v1.5.0 files in the order GitHub lists them, ARM packages first.
    fn release() -> Vec<ReleaseAsset> {
        [
            "android-version.txt",
            "kopuz-1.5.0-1.aarch64.rpm",
            "kopuz-1.5.0-1.x86_64.rpm",
            "kopuz-1.5.0-arm64-v8a.apk",
            "kopuz-1.5.0-src.tar.gz",
            "Kopuz-Qt_1.5.0_aarch64.dmg",
            "Kopuz-Qt_1.5.0_x86_64.AppImage",
            "Kopuz-SwiftUI_1.5.0_aarch64.dmg",
            "Kopuz-WinUI_1.5.0_arm64-setup.exe",
            "Kopuz-WinUI_1.5.0_x64-setup.exe",
            "kopuz_1.5.0-1_amd64.deb",
            "kopuz_1.5.0-1_arm64.deb",
            "Kopuz_1.5.0_aarch64.dmg",
            "Kopuz_1.5.0_x64-setup.exe",
            "Kopuz_1.5.0_x64.msi",
            "Kopuz_1.5.0_x86_64.AppImage",
        ]
        .map(asset)
        .to_vec()
    }

    #[test]
    fn each_matcher_finds_its_own_file() {
        let assets = release();
        for (matcher, expected) in [
            (AssetMatcher::LinuxAppImage, "Kopuz_1.5.0_x86_64.AppImage"),
            (
                AssetMatcher::LinuxQtAppImage,
                "Kopuz-Qt_1.5.0_x86_64.AppImage",
            ),
            (AssetMatcher::LinuxDebX64, "kopuz_1.5.0-1_amd64.deb"),
            (AssetMatcher::LinuxDebArm64, "kopuz_1.5.0-1_arm64.deb"),
            (AssetMatcher::LinuxRpmX64, "kopuz-1.5.0-1.x86_64.rpm"),
            (AssetMatcher::LinuxRpmArm64, "kopuz-1.5.0-1.aarch64.rpm"),
            (AssetMatcher::MacGpuiDmg, "Kopuz_1.5.0_aarch64.dmg"),
            (
                AssetMatcher::MacSwiftUiDmg,
                "Kopuz-SwiftUI_1.5.0_aarch64.dmg",
            ),
            (AssetMatcher::MacQtDmg, "Kopuz-Qt_1.5.0_aarch64.dmg"),
            (AssetMatcher::WinWinUiX64, "Kopuz-WinUI_1.5.0_x64-setup.exe"),
            (
                AssetMatcher::WinWinUiArm64,
                "Kopuz-WinUI_1.5.0_arm64-setup.exe",
            ),
            (AssetMatcher::WinGpuiExe, "Kopuz_1.5.0_x64-setup.exe"),
            (AssetMatcher::WinGpuiMsi, "Kopuz_1.5.0_x64.msi"),
            (AssetMatcher::AndroidApk, "kopuz-1.5.0-arm64-v8a.apk"),
        ] {
            let found = find_asset(matcher, &assets).map(|asset| asset.name.as_str());
            assert_eq!(found, Some(expected), "{matcher:?}");
        }
    }

    #[test]
    fn qt_matchers_fall_back_to_nightly_when_absent_from_stable() {
        let stable = [
            "Kopuz_1.5.0_aarch64.dmg",
            "Kopuz-SwiftUI_1.5.0_aarch64.dmg",
            "Kopuz_1.5.0_x86_64.AppImage",
        ]
        .map(asset)
        .to_vec();
        let nightly = [
            "Kopuz-Nightly-Qt_1.5.0-nightly.20270101.2_aarch64.dmg",
            "Kopuz-Nightly-Qt_1.5.0-nightly.20270101.2_x86_64.AppImage",
            "Kopuz-Nightly_1.5.0-nightly.20270101.2_x86_64.AppImage",
        ]
        .map(asset)
        .to_vec();

        let (linux_qt, is_nightly) =
            resolve_asset(AssetMatcher::LinuxQtAppImage, &stable, &nightly).expect("linux qt");
        assert!(is_nightly);
        assert_eq!(
            linux_qt.name,
            "Kopuz-Nightly-Qt_1.5.0-nightly.20270101.2_x86_64.AppImage"
        );

        let (mac_qt, is_nightly) =
            resolve_asset(AssetMatcher::MacQtDmg, &stable, &nightly).expect("macos qt");
        assert!(is_nightly);
        assert_eq!(
            mac_qt.name,
            "Kopuz-Nightly-Qt_1.5.0-nightly.20270101.2_aarch64.dmg"
        );
    }
}
