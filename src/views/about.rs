//! Biography page: the longer personal and professional story.
//!
//! The home page stays focused on current work. This page owns the narrative
//! and the facts that do not belong in a section teaser.

use dioxus::prelude::*;

use crate::components::{
    ActionLink, ActionVariant, Breadcrumbs, Crumb, ExperienceSection, PageMeta,
};
use crate::data::Locale;

const AVATAR: Asset = asset!("/assets/images/spizeak-avatar.avif");
const AVATAR_640: Asset = asset!("/assets/images/spizeak-avatar-640.avif");
const AVATAR_320: Asset = asset!("/assets/images/spizeak-avatar-320.avif");

/// Full biography page, linked from the primary navigation.
#[component]
pub fn AboutPage() -> Element {
    let locale = use_context::<Locale>();
    let site = locale.site;
    let ui = locale.ui;
    let bio = locale.bio;
    let consulting = locale.consulting;
    let avatar_srcset = format!("{AVATAR_320} 320w, {AVATAR_640} 640w, {AVATAR} 1280w");

    rsx! {
        PageMeta {
            title: format!(
                "{} {} | Rust & WordPress engineer",
                bio.eyebrow, site.name
            ),
            description: bio.intro.to_string(),
            path: "/about".to_string(),
        }
        section {
            id: "about",
            class: "page-in scroll-mt-24 pb-20 pt-28 sm:pb-28 sm:pt-36",
            "aria-labelledby": "about-title",
            div { class: "mx-auto max-w-[1200px] px-6 sm:px-8 lg:px-12",
                Breadcrumbs {
                    items: vec![
                        Crumb::link(ui.home, "/"),
                        Crumb::current(bio.eyebrow),
                    ],
                }

                header { class: "mt-10 grid gap-10 lg:grid-cols-[minmax(0,1fr)_20rem] lg:items-start lg:gap-16",
                    div {
                        p { class: "text-sm text-muted", "{site.role}" }
                        h1 {
                            id: "about-title",
                            class: "mt-4 max-w-3xl font-display text-5xl font-normal leading-[1.02] tracking-tight text-balance text-ink sm:text-6xl lg:text-7xl",
                            "{site.name}"
                        }
                        p { class: "mt-6 max-w-xl text-lg leading-relaxed text-muted sm:text-xl", "{bio.intro}" }
                    }

                    figure { class: "max-w-[20rem] lg:justify-self-end",
                        img {
                            src: AVATAR,
                            srcset: "{avatar_srcset}",
                            sizes: "320px",
                            alt: site.name,
                            width: 320,
                            height: 320,
                            decoding: "async",
                            class: "aspect-square w-full border border-hairline object-cover",
                        }
                        figcaption { class: "mt-4 flex items-baseline justify-between gap-4 border-t border-hairline pt-3",
                            span { class: "text-sm text-ink", "{site.name}" }
                            span { class: "text-xs text-dim", "{site.handle}" }
                        }
                    }
                }

                div { class: "mt-14 grid gap-12 border-t border-hairline pt-10 lg:grid-cols-[0.32fr_0.68fr] lg:items-start lg:gap-x-16",
                    aside { class: "order-2 lg:order-1 lg:sticky lg:top-28",
                        dl {
                            for fact in bio.facts {
                                div {
                                    key: "{fact.label}",
                                    class: "flex items-baseline justify-between gap-6 border-b border-hairline py-3.5",
                                    dt { class: "text-xs uppercase tracking-[0.16em] text-dim", "{fact.label}" }
                                    dd { class: "text-right text-sm text-ink", "{fact.value}" }
                                }
                            }
                        }
                    }

                    div { class: "order-1 max-w-[62ch] space-y-6 lg:order-2",
                        for paragraph in bio.paragraphs {
                            p { class: "text-base leading-relaxed text-muted", "{paragraph}" }
                        }
                    }
                }

                ExperienceSection {}

                div { class: "mt-12 flex flex-wrap items-center gap-x-6 gap-y-3",
                    ActionLink {
                        label: ui.discuss_with_osolo.to_string(),
                        href: consulting.url.to_string(),
                        variant: ActionVariant::Primary,
                        new_tab_note: ui.opens_in_new_tab.to_string(),
                    }
                    ActionLink {
                        label: site.github_cta.to_string(),
                        href: site.github_url.to_string(),
                        variant: ActionVariant::Text,
                        new_tab_note: ui.opens_in_new_tab.to_string(),
                    }
                }
            }
        }
    }
}
