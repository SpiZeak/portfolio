//! Notes: short technical write-ups, presented as text rather than cards.

use dioxus::prelude::*;

use super::icons::{Icon, IconName};
use super::primitives::SectionHeader;
use crate::data::Locale;

#[cfg(target_arch = "wasm32")]
const OPEN_NOTE_KEY: &str = "portfolio.open-note";

/// Notes section for engineering decisions and tradeoffs.
#[component]
pub fn NotesSection() -> Element {
    let locale = use_context::<Locale>();

    // A related-note link opens the matching accordion when the page loads
    // with a hash such as /#two-apps-one-origin.
    use_effect(move || {
        #[cfg(target_arch = "wasm32")]
        {
            if let Some(window) = web_sys::window() {
                let document = window.document();
                if let Ok(hash) = window.location().hash() {
                    let id = hash.trim_start_matches('#');
                    if !id.is_empty() {
                        if let Some(element) = document
                            .as_ref()
                            .and_then(|document| document.get_element_by_id(id))
                        {
                            let _ = element.set_attribute("open", "");
                            element.scroll_into_view();
                        }
                    }
                }

                if let Ok(Some(storage)) = window.session_storage() {
                    if let Ok(Some(id)) = storage.get_item(OPEN_NOTE_KEY) {
                        if let Some(element) = document
                            .as_ref()
                            .and_then(|document| document.get_element_by_id(&id))
                        {
                            let _ = element.set_attribute("open", "");
                            element.scroll_into_view();
                        }
                        let _ = storage.remove_item(OPEN_NOTE_KEY);
                    }
                }
            }
        }
    });

    rsx! {
        section {
            id: "notes",
            class: "scroll-mt-24 border-t border-hairline py-20 sm:py-28",
            div { class: "mx-auto max-w-[1200px] px-6 sm:px-8 lg:px-12",
                div { class: "grid gap-12 lg:grid-cols-[0.36fr_0.64fr] lg:gap-16",
                    SectionHeader {
                        title: locale.notes_section.title.to_string(),
                        intro: locale.notes_section.intro.to_string(),
                    }

                    div { class: "border-y border-hairline",
                        for note in locale.notes {
                            details {
                                key: "{note.id}",
                                id: "{note.id}",
                                class: "group scroll-mt-28 border-b border-hairline last:border-0",
                                summary { class: "flex cursor-pointer list-none items-start justify-between gap-6 py-6 [&::-webkit-details-marker]:hidden",
                                    h3 { class: "font-display text-2xl leading-tight text-ink transition-colors duration-150 group-hover:text-rust",
                                        "{note.title}"
                                    }
                                    span { class: "mt-1 text-dim transition-transform duration-200 group-open:rotate-90",
                                        Icon { name: IconName::ArrowRight, size: 18 }
                                    }
                                }
                                p { class: "max-w-3xl pb-6 text-sm leading-relaxed text-muted", "{note.body}" }
                            }
                        }
                    }
                }
            }
        }
    }
}
