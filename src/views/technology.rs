//! Technology detail page: why and how a tool or language is used.

use dioxus::prelude::*;

use crate::components::{ActionLink, ActionVariant, Breadcrumbs, Crumb, Icon, IconName, PageMeta};
use crate::data::Locale;
use crate::seo;

#[component]
pub fn TechnologyPage(slug: String) -> Element {
    let locale = use_context::<Locale>();
    let site = locale.site;
    let ui = locale.ui;
    let Some(technology) = locale
        .technologies
        .iter()
        .find(|technology| technology.slug == slug)
        .copied()
    else {
        return rsx! {
            super::NotFound { segments: vec!["stack".to_string(), slug] }
        };
    };

    rsx! {
        PageMeta {
            title: format!("{} | {}", technology.name, site.name),
            description: technology.intro.to_string(),
            path: format!("/stack/{}", technology.slug),
            og_type: "article".to_string(),
            extra_json_ld: Some(seo::tech_article_json(&locale, &technology, site.website_url)),
        }
        article { class: "page-in pb-20 pt-28 sm:pb-28 sm:pt-36",
            div { class: "mx-auto max-w-[1200px] px-6 sm:px-8 lg:px-12",
                Breadcrumbs {
                    items: vec![
                        Crumb::link(ui.home, "/"),
                        Crumb::link(locale.toolbox_section.title, "/notes"),
                        Crumb::current(technology.name),
                    ],
                }

                header { class: "mt-8 max-w-3xl",
                    div { class: "flex items-center gap-4",
                        span { class: "grid h-14 w-14 shrink-0 place-items-center border border-hairline font-display text-3xl leading-none text-ink",
                            "{technology.monogram}"
                        }
                        span { class: "text-xs uppercase tracking-[0.18em] text-dim",
                            "{technology.eyebrow}"
                        }
                    }
                    h1 {
                        id: "technology-title",
                        class: "mt-5 font-display text-5xl font-normal leading-[1.02] tracking-tight text-balance text-ink sm:text-6xl",
                        "{technology.name}"
                    }
                    p { class: "mt-4 max-w-2xl text-base leading-relaxed text-muted sm:text-lg",
                        "{technology.tagline}"
                    }
                    p { class: "mt-4 max-w-2xl text-base leading-relaxed text-muted",
                        "{technology.intro}"
                    }
                }

                dl {
                    class: "mt-8 grid max-w-3xl grid-cols-2 gap-x-6 gap-y-4 border-y border-hairline py-5 sm:grid-cols-4",
                    aria_label: ui.project_at_a_glance,
                    for fact in technology.facts {
                        div {
                            key: "{fact.label}",
                            dt { class: "text-xs text-dim", "{fact.label}" }
                            dd { class: "mt-1 text-sm text-ink", "{fact.value}" }
                        }
                    }
                }

                div { class: "mt-16 border-t border-hairline",
                    for section in technology.sections {
                        section {
                            key: "{section.title}",
                            class: "grid gap-4 border-b border-hairline py-10 lg:grid-cols-[0.28fr_0.72fr] lg:gap-12",
                            h2 { class: "font-display text-2xl leading-tight text-ink", "{section.title}" }
                            div {
                                p { class: "max-w-2xl text-base leading-relaxed text-muted", "{section.body}" }
                                if !section.points.is_empty() {
                                    ul { class: "mt-5 grid gap-2 sm:grid-cols-2 sm:gap-x-10",
                                        for point in section.points {
                                            li {
                                                key: "{point}",
                                                class: "flex items-start gap-2.5 text-sm leading-relaxed text-muted",
                                                Icon { name: IconName::Check, size: 15, class: "mt-0.5 text-rust" }
                                                span { "{point}" }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }

                section {
                    class: "mt-12 border-t border-hairline pt-10",
                    aria_labelledby: "technology-related-title",
                    h2 {
                        id: "technology-related-title",
                        class: "text-xs uppercase tracking-[0.18em] text-dim",
                        "{ui.related_work}"
                    }
                    div { class: "mt-4 flex flex-wrap items-center gap-x-6 gap-y-2",
                        for link in technology.related {
                            a {
                                key: "{link.href}",
                                href: "{link.href}",
                                class: "group inline-flex items-center gap-1.5 text-sm text-ink underline decoration-hairline underline-offset-4 transition-colors duration-150 hover:decoration-rust",
                                span { "{link.label}" }
                                Icon {
                                    name: IconName::ArrowRight,
                                    size: 14,
                                    class: "text-dim transition duration-150 group-hover:translate-x-0.5 group-hover:text-rust",
                                }
                            }
                        }
                    }
                }

                div { class: "mt-10 flex flex-col items-start gap-3",
                    h2 { class: "text-xs uppercase tracking-[0.18em] text-dim", "{ui.links}" }
                    for (index, link) in technology.links.iter().enumerate() {
                        ActionLink {
                            key: "{link.href}",
                            label: link.label.to_string(),
                            href: link.href.to_string(),
                            variant: if index == 0 { ActionVariant::Primary } else { ActionVariant::Text },
                            new_tab_note: ui.opens_in_new_tab.to_string(),
                        }
                    }
                }
            }
        }
    }
}
