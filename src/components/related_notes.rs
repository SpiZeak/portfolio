//! Related notes: links from case studies back to individual note pages.

use dioxus::prelude::*;

use super::icons::{Icon, IconName};
use crate::data::Locale;

/// Renders links to notes by id. Unknown ids are ignored.
#[component]
pub fn RelatedNotes(ids: Vec<String>) -> Element {
    let locale = use_context::<Locale>();
    let ui = locale.ui;
    let notes = ids
        .iter()
        .filter_map(|id| locale.notes.iter().find(|note| note.id == id))
        .collect::<Vec<_>>();

    if notes.is_empty() {
        return rsx! {};
    }

    rsx! {
        section {
            class: "mt-12 border-t border-hairline pt-10",
            aria_labelledby: "related-notes-title",
            h2 {
                id: "related-notes-title",
                class: "font-display text-2xl text-ink",
                "{ui.related_notes}"
            }
            div { class: "mt-4 border-y border-hairline",
                for note in notes {
                    Link {
                        key: "{note.id}",
                        to: format!("/notes/{}", note.id),
                        class: "group flex items-start justify-between gap-6 border-b border-hairline py-5 last:border-0",
                        span { class: "font-display text-xl leading-tight text-ink transition-colors duration-150 group-hover:text-rust",
                            "{note.title}"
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
