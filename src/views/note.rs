//! One note page.

use dioxus::prelude::*;

use crate::components::{Crumb, Icon, IconName, PageHeader, PageMeta};
use crate::data::Locale;
use crate::{seo, site_urls};

#[component]
pub fn NotePage(id: String) -> Element {
    let locale = use_context::<Locale>();
    let site = locale.site;
    let ui = locale.ui;
    let Some(note) = locale.notes.iter().find(|note| note.id == id).copied() else {
        return rsx! {
            super::NotFound { segments: vec!["notes".to_string(), id] }
        };
    };
    let related = locale
        .projects
        .iter()
        .filter(|project| project.related_notes.contains(&note.id))
        .collect::<Vec<_>>();
    let origin = site_urls::resolve_for_lang(&format!("/notes/{}", note.id), locale.lang).origin;
    let json_ld = seo::blog_posting_json(&locale, &note, &origin);

    rsx! {
        PageMeta {
            title: format!("{} | {}", note.title, site.name),
            description: note.summary.to_string(),
            path: format!("/notes/{}", note.id),
            og_type: Some("article".to_string()),
            extra_json_ld: Some(json_ld),
        }
        section {
            class: "page-in pb-20 pt-28 sm:pb-28 sm:pt-36",
            "aria-labelledby": "note-title",
            div { class: "mx-auto max-w-[1200px] px-6 sm:px-8 lg:px-12",
                PageHeader {
                    id: Some("note-title".to_string()),
                    title: note.title.to_string(),
                    breadcrumbs: vec![
                        Crumb::link(ui.home, "/"),
                        Crumb::link(locale.toolbox_section.title, "/notes"),
                        Crumb::current(note.title),
                    ],
                }
                article { class: "mt-10 max-w-3xl",
                    p { class: "text-sm text-dim",
                        time { datetime: "{note.published}", "{note.published}" }
                    }
                    p { class: "mt-5 text-base leading-relaxed text-muted sm:text-lg", "{note.body}" }
                }

                if !related.is_empty() {
                    section {
                        class: "mt-16 border-t border-hairline pt-10",
                        aria_labelledby: "related-work-title",
                        h2 {
                            id: "related-work-title",
                            class: "font-display text-2xl text-ink",
                            "{ui.related_work}"
                        }
                        div { class: "mt-4 border-y border-hairline",
                            for project in related {
                                Link {
                                    key: "{project.slug}",
                                    to: format!("/work/{}", project.slug),
                                    class: "group flex items-start justify-between gap-6 border-b border-hairline py-5 last:border-0",
                                    span {
                                        span { class: "block font-display text-xl leading-tight text-ink transition-colors duration-150 group-hover:text-rust",
                                            "{project.title}"
                                        }
                                        span { class: "mt-1 block text-sm text-muted", "{project.subtitle}" }
                                    }
                                    Icon {
                                        name: IconName::ArrowRight,
                                        size: 16,
                                        class: "mt-1 shrink-0 text-dim transition-transform duration-150 group-hover:translate-x-0.5 group-hover:text-rust",
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
