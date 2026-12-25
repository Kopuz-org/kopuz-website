use leptos::context::Provider;
use leptos::prelude::*;
use leptos_fluent::{move_tr, I18n};
use leptos_meta::{Meta, Title};

use crate::app::AboutName;
use crate::download::{DownloadDialog, Installers};
use crate::icons::Icon;
use crate::releases::use_latest_release;
use crate::shell::{
    internal_href, provide_site_theme, simple_mode, Footer, LocaleLinks, Nav, RobotsMeta,
    ThemeColorMeta,
};
use crate::support::{fetch_sponsors_list, sponsor_avatar};

const GITHUB: &str = "https://github.com/Kopuz-org/kopuz";

/// Kept in step with the page: free, no paid tier, the four platforms the
/// download page ships. Every `sameAs` is an official listing whose own
/// website field points back here, which is what ties them to one entity.
fn structured_data(version: &str) -> String {
    let version = version
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '+'))
        .collect::<String>();
    let version = if version.is_empty() {
        String::new()
    } else {
        format!(r#""softwareVersion":"{version}","#)
    };
    format!(
        r#"{{"@context":"https://schema.org","@graph":[{{"@type":"Organization","@id":"https://kopuz.moe/#organization","name":"Kopuz","url":"https://kopuz.moe/","logo":"https://kopuz.moe/logo.svg","sameAs":["https://github.com/Kopuz-org"]}},{{"@type":"WebSite","@id":"https://kopuz.moe/#website","url":"https://kopuz.moe/","name":"Kopuz","publisher":{{"@id":"https://kopuz.moe/#organization"}},"inLanguage":["en","ru","de","nl","fr","es","tr","uk","pl","ar","el","he","hu","id","ja","ko","ro","pt","zh"]}},{{"@type":"SoftwareApplication","@id":"https://kopuz.moe/#software","name":"Kopuz","url":"https://kopuz.moe/","description":"A free, open-source music player for desktop and Android that plays local files, NAS shares, self-hosted servers, and streaming services in one library.","applicationCategory":"MultimediaApplication","applicationSubCategory":"Music player","operatingSystem":"Windows, macOS, Linux, Android",{version}"downloadUrl":"https://kopuz.moe/download","installUrl":"https://kopuz.moe/download","image":"https://kopuz.moe/banner.png","screenshot":"https://kopuz.moe/kopuz-home.png","license":"https://interoperable-europe.ec.europa.eu/collection/eupl/eupl-text-eupl-12","isAccessibleForFree":true,"offers":{{"@type":"Offer","price":"0","priceCurrency":"USD"}},"author":{{"@type":"Person","name":"temidaradev","url":"https://github.com/temidaradev"}},"publisher":{{"@id":"https://kopuz.moe/#organization"}},"sameAs":["https://github.com/Kopuz-org/kopuz","https://play.google.com/store/apps/details?id=moe.kopuz.kopuz","https://flathub.org/apps/moe.kopuz.kopuz","https://store.steampowered.com/app/4733880/Kopuz/"]}}]}}"#
    )
}

/// Screenshots keep their paths across redesigns, so returning visitors would
/// otherwise see cached old captures next to new copy.
fn asset(path: &str) -> String {
    format!("{path}?v={}", crate::app::css_cache_bust())
}

#[component]
pub fn HomePage(i18n: I18n) -> impl IntoView {
    let theme = provide_site_theme();
    let simple = simple_mode();

    view! {
        <Provider value=i18n>
            <Title text=move_tr!(i18n, "home-title")/>
            <Meta name="description" content=move_tr!(i18n, "home-meta-desc")/>
            <Meta name="keywords" content=move_tr!(i18n, "home-meta-keywords")/>
            <RobotsMeta/>
            <Meta property="og:title" content=move_tr!(i18n, "og-title")/>
            <Meta property="og:description" content=move_tr!(i18n, "og-desc")/>
            <Meta name="twitter:title" content=move_tr!(i18n, "twitter-title")/>
            <Meta name="twitter:description" content=move_tr!(i18n, "twitter-desc")/>
            <LocaleLinks base="https://kopuz.moe/"/>
            <ThemeColorMeta/>
            <StructuredData/>
            <div
                class="site"
                class:simple=simple
                class:light=move || !theme.dark.get() && !theme.moe
                class:dark=move || theme.dark.get() && !theme.moe
                class:moe=move || theme.moe
            >
                <Nav/>
                <main>
                    <Hero/>
                    <Sources/>
                    <GetKopuz/>
                    <HomeSponsors/>
                    <AboutName/>
                </main>
                <Footer/>
            </div>
        </Provider>
    }
}

/// Rendered with the release so `softwareVersion` follows the latest tag.
#[component]
fn StructuredData() -> impl IntoView {
    let release = use_latest_release();

    view! {
        <Transition fallback=|| ()>
            {move || release.get().map(|release| view! {
                <script type="application/ld+json" inner_html=structured_data(release.version())></script>
            })}
        </Transition>
    }
}

struct ViewShot {
    id: &'static str,
    image: &'static str,
    width: u32,
    height: u32,
    tab_key: &'static str,
    badge_key: Option<&'static str>,
    caption_key: &'static str,
}

const SHOWCASE: &[ViewShot] = &[
    ViewShot {
        id: "gpui",
        image: "/kopuz-home.png",
        width: 2000,
        height: 1091,
        tab_key: "showcase-tab-gpui",
        badge_key: None,
        caption_key: "showcase-cap-gpui",
    },
    ViewShot {
        id: "winui",
        image: "/kopuz-winui.jpg",
        width: 1870,
        height: 1079,
        tab_key: "showcase-tab-winui",
        badge_key: None,
        caption_key: "showcase-cap-winui",
    },
    ViewShot {
        id: "swiftui",
        image: "/kopuz-swiftui.jpg",
        width: 2000,
        height: 1258,
        tab_key: "showcase-tab-swiftui",
        badge_key: Some("dl-badge-nightly"),
        caption_key: "showcase-cap-swiftui",
    },
    ViewShot {
        id: "qt",
        image: "/kopuz-qt.jpg",
        width: 2000,
        height: 1256,
        tab_key: "showcase-tab-qt",
        badge_key: Some("dl-badge-coming-soon"),
        caption_key: "showcase-cap-qt",
    },
];

fn showcase_text(key: &'static str) -> Signal<String> {
    match key {
        "showcase-tab-gpui" => move_tr!("showcase-tab-gpui"),
        "showcase-tab-winui" => move_tr!("showcase-tab-winui"),
        "showcase-tab-swiftui" => move_tr!("showcase-tab-swiftui"),
        "showcase-tab-qt" => move_tr!("showcase-tab-qt"),
        "showcase-cap-gpui" => move_tr!("showcase-cap-gpui"),
        "showcase-cap-winui" => move_tr!("showcase-cap-winui"),
        "showcase-cap-swiftui" => move_tr!("showcase-cap-swiftui"),
        "showcase-cap-qt" => move_tr!("showcase-cap-qt"),
        "dl-badge-nightly" => move_tr!("dl-badge-nightly"),
        "dl-badge-coming-soon" => move_tr!("dl-badge-coming-soon"),
        _ => Signal::derive(String::new),
    }
}

#[component]
fn Hero() -> impl IntoView {
    let simple = simple_mode();
    let download_href = internal_href("/download");
    let features_href = internal_href("/features");
    let release = use_latest_release();
    let version = move || {
        release
            .get()
            .map(|release| release.version().to_string())
            .filter(|version| !version.is_empty())
            .map(|version| view! { <span class="hero-ver tabular">"v"{version}</span> })
    };

    view! {
        <section class="sec hero-sec" data-title=move_tr!("chapter-home")>
            <div class="wrap">
                <div class="hero">
                    <div class="hero-head">
                        <h1 class="rise rise-1">
                            {move_tr!("hero-title-1")}" "{move_tr!("hero-title-2")}
                        </h1>
                        <p class="lede rise rise-2">{move_tr!("hero-desc-short")}</p>
                        {if simple {
                            view! {
                                <p>
                                    <a href=download_href.clone()>{move_tr!("nav-download")}</a>
                                    " · "
                                    <a href=features_href.clone()>{move_tr!("home-see-all-features")}</a>
                                </p>
                            }.into_any()
                        } else {
                            view! {
                                <div class="hero-actions rise rise-2">
                                    <a
                                        class="btn btn-primary"
                                        href=download_href.clone()
                                        aria-haspopup="dialog"
                                        data-open-download
                                    >
                                        <Icon name="download" size=15/>
                                        <span class="os-generic">{move_tr!("hero-cta-download")}</span>
                                        {["linux", "macos", "windows", "android"].into_iter().map(|os| {
                                            let name = match os {
                                                "linux" => "Linux",
                                                "macos" => "macOS",
                                                "windows" => "Windows",
                                                _ => "Android",
                                            };
                                            view! {
                                                <span class="os-label" data-os=os>
                                                    {move_tr!("hero-cta-download-for")}" "{name}
                                                </span>
                                            }
                                        }).collect_view()}
                                    </a>
                                    <a class="btn btn-ghost" href=download_href>{move_tr!("hero-cta-all")}</a>
                                    <a
                                        class="btn btn-ghost"
                                        href=GITHUB
                                        target="_blank"
                                        rel="noopener noreferrer"
                                    >
                                        <Icon name="github" size=15/>
                                        "GitHub"
                                    </a>
                                </div>
                                <p class="hero-meta rise rise-3">
                                    <Transition fallback=|| ()>{version}</Transition>
                                    <span>"Linux, macOS, Windows & Android"</span>
                                    <span>"EUPL-1.2"</span>
                                </p>
                                <DownloadDialog/>
                            }.into_any()
                        }}
                    </div>

                    {(!simple).then(|| view! {
                        <div class="showcase rise rise-3">
                            <div class="showcase-bar">
                                <div class="showcase-tabs" role="radiogroup" aria-label=move_tr!("features-title")>
                                    {SHOWCASE.iter().enumerate().map(|(index, shot)| view! {
                                        <label class="showcase-tab">
                                            <input
                                                type="radio"
                                                name="hero-shot-view"
                                                value=shot.id
                                                checked=index == 0
                                            />
                                            <span>{showcase_text(shot.tab_key)}</span>
                                            {shot.badge_key.map(|key| view! {
                                                <span class="showcase-pill">{showcase_text(key)}</span>
                                            })}
                                        </label>
                                    }).collect_view()}
                                </div>
                                <a class="text-link showcase-more" href=features_href>
                                    {move_tr!("home-see-all-features")}
                                    <Icon name="arrow-up-right" size=14/>
                                </a>
                            </div>

                            {SHOWCASE.iter().enumerate().map(|(index, shot)| {
                                let label = showcase_text(shot.tab_key);
                                view! {
                                    <figure class="showcase-frame" data-shot=shot.id>
                                        <a class="shot-link" href=asset(shot.image) data-zoom>
                                            <img
                                                class="hero-shot"
                                                src=asset(shot.image)
                                                alt=label
                                                width=shot.width
                                                height=shot.height
                                                loading=if index == 0 { "eager" } else { "lazy" }
                                                fetchpriority=if index == 0 { "high" } else { "auto" }
                                                decoding="async"
                                            />
                                        </a>
                                        <figcaption class="showcase-caption">
                                            {showcase_text(shot.caption_key)}
                                        </figcaption>
                                    </figure>
                                }
                            }).collect_view()}

                            <dialog class="zoom" tabindex="-1" data-zoom-dialog>
                                <img alt="" width="2000" height="1091"/>
                                <button
                                    type="button"
                                    class="btn btn-ghost btn-icon zoom-close"
                                    aria-label=move_tr!("dl-dialog-close")
                                    data-close-dialog
                                >
                                    <Icon name="x" size=16/>
                                </button>
                            </dialog>
                        </div>
                    })}
                </div>
            </div>
        </section>
    }
}

struct Source {
    name_key: &'static str,
    anchor: &'static str,
}

const SOURCES: &[Source] = &[
    Source {
        name_key: "source-local",
        anchor: "src-local",
    },
    Source {
        name_key: "source-smb",
        anchor: "src-smb",
    },
    Source {
        name_key: "source-audiocd",
        anchor: "src-audiocd",
    },
    Source {
        name_key: "features-source-jellyfin",
        anchor: "src-jellyfin",
    },
    Source {
        name_key: "source-navidrome",
        anchor: "src-navidrome",
    },
    Source {
        name_key: "features-source-nextcloud",
        anchor: "src-nextcloud",
    },
    Source {
        name_key: "features-source-ytmusic",
        anchor: "src-ytmusic",
    },
    Source {
        name_key: "features-source-spotify",
        anchor: "src-spotify",
    },
    Source {
        name_key: "features-source-applemusic",
        anchor: "src-applemusic",
    },
    Source {
        name_key: "features-source-soundcloud",
        anchor: "src-soundcloud",
    },
    Source {
        name_key: "source-clippsly",
        anchor: "src-clippsly",
    },
    Source {
        name_key: "source-radio",
        anchor: "features",
    },
];

fn source_name(key: &'static str) -> Signal<String> {
    match key {
        "source-local" => move_tr!("source-local"),
        "source-navidrome" => move_tr!("source-navidrome"),
        "source-smb" => move_tr!("source-smb"),
        "source-clippsly" => move_tr!("source-clippsly"),
        "source-audiocd" => move_tr!("source-audiocd"),
        "source-radio" => move_tr!("source-radio"),
        "features-source-jellyfin" => move_tr!("features-source-jellyfin"),
        "features-source-nextcloud" => move_tr!("features-source-nextcloud"),
        "features-source-ytmusic" => move_tr!("features-source-ytmusic"),
        "features-source-applemusic" => move_tr!("features-source-applemusic"),
        "features-source-soundcloud" => move_tr!("features-source-soundcloud"),
        "features-source-spotify" => move_tr!("features-source-spotify"),
        _ => Signal::derive(String::new),
    }
}

#[component]
fn Sources() -> impl IntoView {
    let guides_href = internal_href("/guides");

    view! {
        <section class="sec sources-sec" data-title=move_tr!("chapter-sources")>
            <div class="wrap sources-row">
                <div class="sources-label">
                    <h2>{move_tr!("home-sources-title")}</h2>
                    <a class="text-link" href=guides_href>
                        {move_tr!("guides-title")}
                        <Icon name="arrow-up-right" size=14/>
                    </a>
                </div>
                <ul class="source-list">
                    {SOURCES.iter().map(|source| {
                        let href = internal_href(&format!("/features#{}", source.anchor));
                        view! {
                            <li>
                                <a href=href>{source_name(source.name_key)}</a>
                            </li>
                        }
                    }).collect_view()}
                </ul>
            </div>
        </section>
    }
}

#[component]
fn GetKopuz() -> impl IntoView {
    let download_href = internal_href("/download");

    view! {
        <section class="sec get-sec" data-title=move_tr!("chapter-download")>
            <div class="wrap">
                <h2>{move_tr!("home-get-title")}</h2>
                <Installers group="dl-os"/>
                <p class="get-also">
                    <a href=download_href>{move_tr!("home-also-on")}</a>
                </p>
            </div>
        </section>
    }
}

#[component]
fn HomeSponsors() -> impl IntoView {
    let sponsors_list = Resource::new(|| (), |_| async move { fetch_sponsors_list().await });

    view! {
        <section class="sec home-sponsors" data-title=move_tr!("chapter-sponsors")>
            <div class="wrap">
                <div class="sponsors-head">
                    <h2>{move_tr!("home-sponsors-title")}</h2>
                    <a
                        class="text-link"
                        href="https://github.com/sponsors/temidaradev"
                        target="_blank"
                        rel="noopener noreferrer"
                    >
                        <Icon name="heart" size=14/>
                        {move_tr!("home-sponsor-cta")}
                    </a>
                </div>
                <Suspense fallback=|| ()>
                    {move || sponsors_list.get().map(|sponsors| {
                        let tiers = sponsors.tiers();
                        let monthly = counted(move_tr!("sponsors-tier-monthly"), tiers.monthly.len());
                        let past_monthly = counted(
                            move_tr!("sponsors-tier-past-monthly"),
                            tiers.past_monthly.len(),
                        );
                        let one_time = counted(
                            move_tr!("sponsors-tier-one-time"),
                            tiers.one_time.len(),
                        );

                        view! {
                            <div class="sponsor-tiers">
                                <SponsorTierRow
                                    label=move_tr!("sponsors-tier-special")
                                    logins=tiers.special
                                    size=48
                                />
                                <SponsorTierRow label=monthly logins=tiers.monthly size=34/>
                                <SponsorTierRow
                                    label=past_monthly
                                    logins=tiers.past_monthly
                                    size=34
                                />
                                <SponsorTierRow label=one_time logins=tiers.one_time size=34/>
                            </div>
                        }
                    })}
                </Suspense>
            </div>
        </section>
    }
}

fn counted(label: Signal<String>, count: usize) -> Signal<String> {
    Signal::derive(move || format!("{} \u{b7} {count}", label.get()))
}

#[component]
fn SponsorTierRow(label: Signal<String>, logins: Vec<String>, size: u32) -> impl IntoView {
    let avatars_class = if size > 36 {
        "sponsor-avatars sponsor-avatars-lg"
    } else {
        "sponsor-avatars"
    };

    (!logins.is_empty()).then(move || {
        view! {
            <div class="sponsor-tier">
                <span class="sponsor-tier-label">{label}</span>
                <div class=avatars_class>
                    {logins
                        .into_iter()
                        .map(|login| sponsor_avatar(&login, size))
                        .collect_view()}
                </div>
            </div>
        }
    })
}

#[cfg(test)]
mod home_tests {
    use super::*;
    use crate::features::SOURCE_ANCHORS;
    use crate::support::SponsorsList;

    #[test]
    fn every_source_anchor_exists_on_the_features_page() {
        for source in SOURCES {
            assert!(
                source.anchor == "features"
                    || SOURCE_ANCHORS
                        .iter()
                        .any(|(anchor, _)| *anchor == source.anchor),
                "unknown features anchor: {}",
                source.anchor
            );
        }
    }

    #[test]
    fn structured_data_is_valid_json_for_every_locale() {
        let languages: Vec<Vec<String>> =
            serde_json::from_str(include_str!("../locales/languages.json")).unwrap();
        let ids: Vec<&str> = languages.iter().map(|row| row[0].as_str()).collect();

        for version in ["1.0.1", ""] {
            let data: serde_json::Value = serde_json::from_str(&structured_data(version)).unwrap();
            let graph = data["@graph"].as_array().unwrap();
            let website = graph
                .iter()
                .find(|node| node["@type"] == "WebSite")
                .unwrap();
            assert_eq!(website["inLanguage"], serde_json::json!(ids));
            let app = graph
                .iter()
                .find(|node| node["@type"] == "SoftwareApplication")
                .unwrap();
            assert_eq!(app["softwareVersion"].as_str().unwrap_or(""), version);
        }
    }

    #[test]
    fn structured_data_drops_unsafe_version_characters() {
        assert!(!structured_data("1.0\"</script>").contains("</script>"));
    }

    #[test]
    fn sponsors_fallback_is_not_empty() {
        assert!(!SponsorsList::fallback().current.is_empty());
    }
}
