//! Related notes: deep links from case studies back to the Notes section.

use dioxus::prelude::*;

use super::icons::{Icon, IconName};
use crate::data::Locale;

#[cfg(target_arch = "wasm32")]
const OPEN_NOTE_KEY: &str = "portfolio.open-note";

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
                class: "scroll-mt-28 font-display text-2xl text-ink",
                "{ui.related_notes}"
            }
            div { class: "mt-4 border-y border-hairline",
                for note in notes {
                    a {
                        key: "{note.id}",
                        href: format!("/#{}", note.id),
                        onclick: {
                            #[cfg(target_arch = "wasm32")]
                            let id = note.id.to_string();
                            move |_| {
                                #[cfg(target_arch = "wasm32")]
                                {
                                    if let Some(window) = web_sys::window() {
                                        let mut opened = false;
                                        if let Some(element) = window
                                            .document()
                                            .and_then(|document| document.get_element_by_id(&id))
                                        {
                                            let _ = element.set_attribute("open", "");
                                            element.scroll_into_view();
                                            opened = true;
                                        }
                                        if !opened {
                                            if let Ok(Some(storage)) = window.session_storage() {
                                                let _ = storage.set_item(OPEN_NOTE_KEY, &id);
                                            }
                                        }
                                    }
                                }
                            }
                        },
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
