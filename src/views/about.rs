//! Biography page: the longer personal and professional story.
//!
//! The home page stays focused on current work. This page owns the narrative
//! and the facts that do not belong in a section teaser.

use dioxus::prelude::*;

use crate::components::{ActionLink, ActionVariant, Breadcrumbs, Crumb, PageMeta, StackSection};
use crate::data::Locale;

const AVATAR: Asset = asset!("/assets/images/spizeak-avatar.avif");

/// Full biography page, linked from the primary navigation.
#[component]
pub fn AboutPage() -> Element {
    let locale = use_context::<Locale>();
    let site = locale.site;
    let ui = locale.ui;
    let bio = locale.bio;
    let consulting = locale.consulting;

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

                div { class: "mt-10 grid gap-12 lg:grid-cols-[0.36fr_0.64fr] lg:grid-rows-[auto_1fr_auto] lg:gap-x-16 lg:gap-y-10",
                    header { class: "lg:col-start-1 lg:row-start-1",
                        p { class: "text-sm text-muted", "{bio.eyebrow}" }
                        h1 {
                            id: "about-title",
                            class: "mt-4 font-display text-5xl font-normal leading-[1.02] tracking-tight text-balance text-ink sm:text-6xl",
                            "{site.name}"
                        }
                        p { class: "mt-4 text-sm text-dim", "{site.role}" }
                        p { class: "mt-6 text-base leading-relaxed text-muted", "{bio.intro}" }
                    }

                    div { class: "lg:col-start-2 lg:row-span-2 lg:row-start-1",
                        div { class: "space-y-6",
                            for paragraph in bio.paragraphs {
                                p { class: "text-base leading-relaxed text-muted", "{paragraph}" }
                            }
                        }

                        div { class: "mt-12",
                            h2 { class: "font-display text-2xl leading-tight text-ink", "{ui.bio_timeline}" }
                            ol { class: "mt-5 border-t border-hairline",
                                for entry in bio.timeline {
                                    li {
                                        key: "{entry.title}",
                                        class: "grid gap-2 border-b border-hairline py-5 sm:grid-cols-[0.28fr_0.72fr] sm:gap-6",
                                        span { class: "text-sm text-dim", "{entry.period}" }
                                        div {
                                            p { class: "text-base text-ink", "{entry.title}" }
                                            p { class: "mt-1 text-sm leading-relaxed text-muted", "{entry.body}" }
                                        }
                                    }
                                }
                            }
                        }
                    }

                    div { class: "lg:col-start-1 lg:row-start-2",
                        figure { class: "max-w-[20rem]",
                            img {
                                src: AVATAR,
                                alt: site.name,
                                width: 320,
                                height: 320,
                                class: "aspect-square w-full border border-hairline object-cover grayscale-[40%] transition-[filter] duration-500 hover:grayscale-0",
                            }
                            figcaption { class: "mt-4 flex items-baseline justify-between gap-4 border-t border-hairline pt-3",
                                span { class: "text-sm text-ink", "{site.name}" }
                                span { class: "text-xs text-dim", "{site.handle}" }
                            }
                        }

                        dl { class: "mt-10 border-t border-hairline",
                            for fact in bio.facts {
                                div {
                                    key: "{fact.label}",
                                    class: "grid gap-1 border-b border-hairline py-4 sm:grid-cols-[0.4fr_0.6fr] sm:gap-4",
                                    dt { class: "text-sm text-dim", "{fact.label}" }
                                    dd { class: "text-sm text-ink", "{fact.value}" }
                                }
                            }
                        }
                    }

                    div { class: "flex flex-wrap items-center gap-x-6 gap-y-3 lg:col-start-2 lg:row-start-3",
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
        StackSection {}
    }
}
