use leptos::prelude::*;
use leptos_fluent::move_tr;

use crate::icons::Icon;
use crate::releases::{use_latest_nightly, use_latest_release, ReleaseAsset};

const RELEASES: &str = "https://github.com/Kopuz-org/kopuz/releases/latest";
const ALL_RELEASES: &str = "https://github.com/Kopuz-org/kopuz/releases";
const FLATHUB: &str = "https://flathub.org/apps/moe.kopuz.kopuz";
const GOOGLE_PLAY: &str = "https://play.google.com/store/apps/details?id=moe.kopuz.kopuz";

/// Tab order. The first is selected until the page script picks the visitor's.
const ORDER: [&str; 4] = ["linux", "macos", "windows", "android"];

#[derive(Clone, Copy, PartialEq, Eq)]
enum AssetMatcher {
    LinuxAppImage,
    LinuxDeb,
    LinuxRpm,
    MacGpuiDmg,
    MacSwiftUiNightlyDmg,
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
        match self {
            Self::LinuxAppImage => lower.ends_with(".appimage"),
            Self::LinuxDeb => lower.ends_with(".deb"),
            Self::LinuxRpm => lower.ends_with(".rpm"),
            Self::MacGpuiDmg => lower.ends_with(".dmg") && !lower.contains("swiftui"),
            Self::MacSwiftUiNightlyDmg => lower.ends_with(".dmg") && lower.contains("swiftui"),
            Self::WinWinUiX64 => {
                lower.ends_with(".exe") && lower.contains("winui") && lower.contains("x64")
            }
            Self::WinWinUiArm64 => {
                lower.ends_with(".exe") && lower.contains("winui") && lower.contains("arm64")
            }
            Self::WinGpuiExe => lower.ends_with(".exe") && !lower.contains("winui"),
            Self::WinGpuiMsi => lower.ends_with(".msi"),
            Self::AndroidApk => lower.ends_with(".apk"),
        }
    }

    fn label_key(self) -> &'static str {
        match self {
            Self::LinuxAppImage => "dl-file-appimage",
            Self::LinuxDeb => "dl-file-deb",
            Self::LinuxRpm => "dl-file-rpm",
            Self::MacGpuiDmg => "dl-file-dmg",
            Self::MacSwiftUiNightlyDmg => "dl-file-swiftui-dmg",
            Self::WinWinUiX64 => "dl-file-exe-x64",
            Self::WinWinUiArm64 => "dl-file-exe-arm64",
            Self::WinGpuiExe => "dl-file-exe",
            Self::WinGpuiMsi => "dl-file-msi",
            Self::AndroidApk => "dl-file-apk",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum EditionKind {
    Recommended,
    Stable,
    Nightly,
    ComingSoon,
}

struct Edition {
    id: &'static str,
    title_key: &'static str,
    desc_key: &'static str,
    kind: EditionKind,
    badge_key: &'static str,
    matchers: &'static [AssetMatcher],
    store: Option<(&'static str, &'static str)>,
    note_key: Option<&'static str>,
}

pub(crate) struct Platform {
    pub(crate) id: &'static str,
    pub(crate) name_key: &'static str,
    pub(crate) note_key: Option<&'static str>,
    editions: &'static [Edition],
}

pub(crate) const PLATFORMS: &[Platform] = &[
    Platform {
        id: "linux",
        name_key: "platforms-linux",
        note_key: None,
        editions: &[
            Edition {
                id: "linux-gpui",
                title_key: "dl-ed-gpui-title",
                desc_key: "dl-ed-linux-gpui-desc",
                kind: EditionKind::Recommended,
                badge_key: "dl-badge-recommended",
                matchers: &[
                    AssetMatcher::LinuxAppImage,
                    AssetMatcher::LinuxDeb,
                    AssetMatcher::LinuxRpm,
                ],
                store: Some(("Flathub", FLATHUB)),
                note_key: None,
            },
            Edition {
                id: "linux-qt",
                title_key: "dl-ed-qt-title",
                desc_key: "dl-ed-linux-qt-desc",
                kind: EditionKind::ComingSoon,
                badge_key: "dl-badge-coming-soon",
                matchers: &[],
                store: None,
                note_key: None,
            },
        ],
    },
    Platform {
        id: "macos",
        name_key: "platforms-macos",
        note_key: Some("platforms-macos-note"),
        editions: &[
            Edition {
                id: "macos-gpui",
                title_key: "dl-ed-gpui-title",
                desc_key: "dl-ed-macos-gpui-desc",
                kind: EditionKind::Recommended,
                badge_key: "dl-badge-recommended",
                matchers: &[AssetMatcher::MacGpuiDmg],
                store: None,
                note_key: Some("dl-ed-macos-gpui-note"),
            },
            Edition {
                id: "macos-swiftui",
                title_key: "dl-ed-swiftui-title",
                desc_key: "dl-ed-macos-swiftui-desc",
                kind: EditionKind::Nightly,
                badge_key: "dl-badge-nightly",
                matchers: &[AssetMatcher::MacSwiftUiNightlyDmg],
                store: None,
                note_key: Some("dl-ed-macos-swiftui-note"),
            },
            Edition {
                id: "macos-qt",
                title_key: "dl-ed-qt-title",
                desc_key: "dl-ed-macos-qt-desc",
                kind: EditionKind::ComingSoon,
                badge_key: "dl-badge-coming-soon",
                matchers: &[],
                store: None,
                note_key: None,
            },
        ],
    },
    Platform {
        id: "windows",
        name_key: "platforms-windows",
        note_key: None,
        editions: &[
            Edition {
                id: "windows-winui",
                title_key: "dl-ed-winui-title",
                desc_key: "dl-ed-winui-desc",
                kind: EditionKind::Recommended,
                badge_key: "dl-badge-native",
                matchers: &[AssetMatcher::WinWinUiX64, AssetMatcher::WinWinUiArm64],
                store: None,
                note_key: None,
            },
            Edition {
                id: "windows-gpui",
                title_key: "dl-ed-gpui-title",
                desc_key: "dl-ed-windows-gpui-desc",
                kind: EditionKind::Stable,
                badge_key: "dl-badge-classic",
                matchers: &[AssetMatcher::WinGpuiExe, AssetMatcher::WinGpuiMsi],
                store: None,
                note_key: None,
            },
        ],
    },
    Platform {
        id: "android",
        name_key: "platforms-android",
        note_key: Some("platforms-android-note"),
        editions: &[Edition {
            id: "android-compose",
            title_key: "dl-ed-android-title",
            desc_key: "dl-ed-android-desc",
            kind: EditionKind::Recommended,
            badge_key: "dl-badge-recommended",
            matchers: &[AssetMatcher::AndroidApk],
            store: Some(("Google Play", GOOGLE_PLAY)),
            note_key: None,
        }],
    },
];

fn match_assets<'a>(
    matchers: &[AssetMatcher],
    assets: &'a [ReleaseAsset],
) -> Vec<(AssetMatcher, &'a ReleaseAsset)> {
    matchers
        .iter()
        .filter_map(|&matcher| {
            assets
                .iter()
                .find(|asset| matcher.matches(&asset.name))
                .map(|asset| (matcher, asset))
        })
        .collect()
}

fn label_for(key: &'static str) -> Signal<String> {
    match key {
        "dl-file-exe" => move_tr!("dl-file-exe"),
        "dl-file-exe-x64" => move_tr!("dl-file-exe-x64"),
        "dl-file-exe-arm64" => move_tr!("dl-file-exe-arm64"),
        "dl-file-msi" => move_tr!("dl-file-msi"),
        "dl-file-dmg" => move_tr!("dl-file-dmg"),
        "dl-file-swiftui-dmg" => move_tr!("dl-file-swiftui-dmg"),
        "dl-file-appimage" => move_tr!("dl-file-appimage"),
        "dl-file-deb" => move_tr!("dl-file-deb"),
        "dl-file-rpm" => move_tr!("dl-file-rpm"),
        "dl-file-apk" => move_tr!("dl-file-apk"),
        "dl-ed-gpui-title" => move_tr!("dl-ed-gpui-title"),
        "dl-ed-linux-gpui-desc" => move_tr!("dl-ed-linux-gpui-desc"),
        "dl-ed-macos-gpui-desc" => move_tr!("dl-ed-macos-gpui-desc"),
        "dl-ed-macos-gpui-note" => move_tr!("dl-ed-macos-gpui-note"),
        "dl-ed-windows-gpui-desc" => move_tr!("dl-ed-windows-gpui-desc"),
        "dl-ed-winui-title" => move_tr!("dl-ed-winui-title"),
        "dl-ed-winui-desc" => move_tr!("dl-ed-winui-desc"),
        "dl-ed-swiftui-title" => move_tr!("dl-ed-swiftui-title"),
        "dl-ed-macos-swiftui-desc" => move_tr!("dl-ed-macos-swiftui-desc"),
        "dl-ed-macos-swiftui-note" => move_tr!("dl-ed-macos-swiftui-note"),
        "dl-ed-qt-title" => move_tr!("dl-ed-qt-title"),
        "dl-ed-linux-qt-desc" => move_tr!("dl-ed-linux-qt-desc"),
        "dl-ed-macos-qt-desc" => move_tr!("dl-ed-macos-qt-desc"),
        "dl-ed-android-title" => move_tr!("dl-ed-android-title"),
        "dl-ed-android-desc" => move_tr!("dl-ed-android-desc"),
        "dl-badge-recommended" => move_tr!("dl-badge-recommended"),
        "dl-badge-native" => move_tr!("dl-badge-native"),
        "dl-badge-classic" => move_tr!("dl-badge-classic"),
        "dl-badge-nightly" => move_tr!("dl-badge-nightly"),
        "dl-badge-coming-soon" => move_tr!("dl-badge-coming-soon"),
        _ => Signal::derive(String::new),
    }
}

/// The hero's download button opens this instead of leaving the page.
#[component]
pub(crate) fn DownloadDialog() -> impl IntoView {
    let release = use_latest_release();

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
            <Transition fallback=|| ()>
                {move || {
                    release
                        .get()
                        .map(|release| release.tag_name)
                        .filter(|version| !version.is_empty())
                        .map(|version| view! {
                            <p class="dl-dialog-status">
                                {move_tr!("dl-dialog-ready", { "version" => version.clone() })}
                            </p>
                        })
                }}
            </Transition>
            <Installers group="dl-os-dialog"/>
            <a class="text-link dl-dialog-release" href=RELEASES target="_blank" rel="noopener noreferrer">
                {move_tr!("dl-dialog-release")}
                <Icon name="arrow-up-right" size=14/>
            </a>
        </dialog>
    }
}

/// One tab per platform (pure-CSS radio tabs so it works before hydration),
/// showing clear frontend editions for each OS.
/// `group` names the radio set, so two pickers on one page stay independent.
#[component]
pub(crate) fn Installers(group: &'static str) -> impl IntoView {
    let release = use_latest_release();
    let nightly = use_latest_nightly();

    view! {
        <Transition fallback=move || view! {
            <InstallerTabs
                group
                stable_assets=Vec::new()
                nightly_assets=Vec::new()
                nightly_tag=String::new()
            />
        }>
            {move || {
                let stable_assets = release.get().map(|r| r.assets).unwrap_or_default();
                let (nightly_assets, nightly_tag) = nightly
                    .get()
                    .map(|r| (r.assets, r.tag_name))
                    .unwrap_or_default();
                view! {
                    <InstallerTabs
                        group
                        stable_assets=stable_assets
                        nightly_assets=nightly_assets
                        nightly_tag=nightly_tag
                    />
                }
            }}
        </Transition>
    }
}

#[component]
fn InstallerTabs(
    group: &'static str,
    stable_assets: Vec<ReleaseAsset>,
    nightly_assets: Vec<ReleaseAsset>,
    nightly_tag: String,
) -> impl IntoView {
    view! {
        <div class="dl-picker" data-os-picker>
            <div class="dl-tabs" role="radiogroup" aria-label=move_tr!("platforms-title")>
                {ORDER.into_iter().map(|id| view! {
                    <label class="dl-tab" data-os-tab=id>
                        <input type="radio" name=group value=id checked=id == ORDER[0]/>
                        <span>{platform_text(platform(id).name_key)}</span>
                        <span class="dl-this">{move_tr!("dl-this-device")}</span>
                    </label>
                }).collect_view()}
            </div>
            {ORDER.into_iter().map(|id| {
                let entry = platform(id);
                let note = entry.note_key.map(platform_text);
                let nightly_tag = nightly_tag.clone();
                view! {
                    <div class="dl-panel" data-os=id>
                        {note.map(|note| view! { <p class="dl-note"><span>{note}</span></p> })}
                        <div class="dl-editions">
                            {entry.editions.iter().map(|edition| {
                                let is_nightly = edition.kind == EditionKind::Nightly;
                                let is_soon = edition.kind == EditionKind::ComingSoon;
                                let pool = if is_nightly { &nightly_assets } else { &stable_assets };
                                let matched = match_assets(edition.matchers, pool);

                                // First file or store becomes the prominent download action; the
                                // rest render as clean inline links underneath.
                                let (primary_btn, extra_links) = if is_soon {
                                    (None, Vec::new())
                                } else if let Some((store_name, store_href)) = edition.store {
                                    let btn = view! {
                                        <a
                                            class="btn btn-primary dl-ed-btn"
                                            href=store_href
                                            target="_blank"
                                            rel="noopener noreferrer"
                                        >
                                            <span>{store_name}</span>
                                            <Icon name="arrow-up-right" size=15/>
                                        </a>
                                    }
                                    .into_any();
                                    let links = matched
                                        .into_iter()
                                        .map(|(matcher, asset)| {
                                            view! {
                                                <li>
                                                    <a class="dl-alt" href=asset.url.clone() title=asset.name.clone()>
                                                        {label_for(matcher.label_key())}
                                                    </a>
                                                </li>
                                            }
                                            .into_any()
                                        })
                                        .collect::<Vec<_>>();
                                    (Some(btn), links)
                                } else if let Some((first_matcher, first_asset)) = matched.first() {
                                    let btn_class = if edition.kind == EditionKind::Recommended {
                                        "btn btn-primary dl-ed-btn"
                                    } else {
                                        "btn btn-ghost dl-ed-btn"
                                    };
                                    let btn = view! {
                                        <a
                                            class=btn_class
                                            href=first_asset.url.clone()
                                            title=first_asset.name.clone()
                                        >
                                            <Icon name="download" size=15/>
                                            <span>{label_for(first_matcher.label_key())}</span>
                                        </a>
                                    }
                                    .into_any();
                                    let links = matched
                                        .iter()
                                        .skip(1)
                                        .map(|(matcher, asset)| {
                                            view! {
                                                <li>
                                                    <a class="dl-alt" href=asset.url.clone() title=asset.name.clone()>
                                                        {label_for(matcher.label_key())}
                                                    </a>
                                                </li>
                                            }
                                            .into_any()
                                        })
                                        .collect::<Vec<_>>();
                                    (Some(btn), links)
                                } else {
                                    let fallback_href = if is_nightly { ALL_RELEASES } else { RELEASES };
                                    let btn_class = if edition.kind == EditionKind::Recommended {
                                        "btn btn-primary dl-ed-btn"
                                    } else {
                                        "btn btn-ghost dl-ed-btn"
                                    };
                                    let btn = view! {
                                        <a
                                            class=btn_class
                                            href=fallback_href
                                            target="_blank"
                                            rel="noopener noreferrer"
                                        >
                                            <span>
                                                {if is_nightly {
                                                    move_tr!("dl-nightly-page")
                                                } else {
                                                    move_tr!("dl-release-page")
                                                }}
                                            </span>
                                            <Icon name="arrow-up-right" size=15/>
                                        </a>
                                    }
                                    .into_any();
                                    (Some(btn), Vec::new())
                                };

                                let row_class = match edition.kind {
                                    EditionKind::Recommended => "dl-edition dl-edition-rec",
                                    EditionKind::Stable => "dl-edition",
                                    EditionKind::Nightly => "dl-edition dl-edition-nightly",
                                    EditionKind::ComingSoon => "dl-edition dl-edition-soon",
                                };
                                let badge_class = match edition.kind {
                                    EditionKind::Recommended => "dl-badge dl-badge-rec",
                                    EditionKind::Stable => "dl-badge",
                                    EditionKind::Nightly => "dl-badge dl-badge-nightly",
                                    EditionKind::ComingSoon => "dl-badge dl-badge-soon",
                                };
                                let tag_badge = (is_nightly && !nightly_tag.is_empty())
                                    .then(|| nightly_tag.clone());
                                let has_extra = !extra_links.is_empty();

                                view! {
                                    <article class=row_class data-edition=edition.id>
                                        <div class="dl-edition-info">
                                            <div class="dl-edition-head">
                                                <h3 class="dl-edition-title">{label_for(edition.title_key)}</h3>
                                                <span class=badge_class>{label_for(edition.badge_key)}</span>
                                            </div>
                                            <p class="dl-edition-desc">{label_for(edition.desc_key)}</p>
                                            {edition.note_key.map(|key| view! {
                                                <p class="dl-edition-note">
                                                    {label_for(key)}
                                                    {tag_badge.map(|tag| view! {
                                                        " "
                                                        <code class="dl-tag">{tag}</code>
                                                    })}
                                                </p>
                                            })}
                                        </div>
                                        {(!is_soon).then(|| view! {
                                            <div class="dl-edition-actions">
                                                {primary_btn}
                                                {has_extra.then(|| view! {
                                                    <ul class="dl-more">{extra_links}</ul>
                                                })}
                                            </div>
                                        })}
                                    </article>
                                }
                            }).collect_view()}
                        </div>
                    </div>
                }
            }).collect_view()}
            <p class="dl-shared-note">{move_tr!("dl-shared-engine-note")}</p>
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
    let release = use_latest_release();
    let release_label = move_tr!("hero-release");
    let release_line = move || {
        let version = release
            .get()
            .map(|release| release.version().to_string())
            .unwrap_or_default();
        if version.is_empty() {
            String::new()
        } else {
            format!("{} v{version}", release_label.get())
        }
    };

    view! {
        <section class="sec dl-head" id="downloads" data-title=move_tr!("chapter-download")>
            <div class="wrap">
                <h1>{move_tr!("platforms-title")}</h1>
                <Transition fallback=|| ()>
                    {move || {
                        let line = release_line();
                        (!line.is_empty())
                            .then(|| view! { <p class="dl-version tabular">{line}</p> })
                    }}
                </Transition>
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

    #[test]
    fn separates_winui_and_gpui_windows_installers() {
        let assets = vec![
            asset("Kopuz-WinUI_1.4.0_arm64-setup.exe"),
            asset("Kopuz-WinUI_1.4.0_x64-setup.exe"),
            asset("Kopuz_1.4.0_x64-setup.exe"),
            asset("Kopuz_1.4.0_x64.msi"),
        ];

        let winui = match_assets(
            &[AssetMatcher::WinWinUiX64, AssetMatcher::WinWinUiArm64],
            &assets,
        );
        assert_eq!(winui.len(), 2);
        // x64 must always come first, even when GitHub returns arm64 alphabetically first.
        assert_eq!(winui[0].1.name, "Kopuz-WinUI_1.4.0_x64-setup.exe");
        assert_eq!(winui[1].1.name, "Kopuz-WinUI_1.4.0_arm64-setup.exe");

        let gpui = match_assets(
            &[AssetMatcher::WinGpuiExe, AssetMatcher::WinGpuiMsi],
            &assets,
        );
        assert_eq!(gpui.len(), 2);
        assert_eq!(gpui[0].1.name, "Kopuz_1.4.0_x64-setup.exe");
        assert_eq!(gpui[1].1.name, "Kopuz_1.4.0_x64.msi");
    }

    #[test]
    fn separates_macos_gpui_and_swiftui_nightly_dmgs() {
        let stable = vec![asset("Kopuz_1.4.0_aarch64.dmg")];
        let nightly = vec![
            asset("Kopuz-Nightly_1.4.0-nightly.20261224_aarch64.dmg"),
            asset("Kopuz-Nightly-SwiftUI_1.4.0-nightly.20261224_aarch64.dmg"),
        ];

        let gpui = match_assets(&[AssetMatcher::MacGpuiDmg], &stable);
        assert_eq!(gpui.len(), 1);
        assert_eq!(gpui[0].1.name, "Kopuz_1.4.0_aarch64.dmg");

        let swiftui = match_assets(&[AssetMatcher::MacSwiftUiNightlyDmg], &nightly);
        assert_eq!(swiftui.len(), 1);
        assert_eq!(
            swiftui[0].1.name,
            "Kopuz-Nightly-SwiftUI_1.4.0-nightly.20261224_aarch64.dmg"
        );
    }
}
