//! Notes: short technical write-ups, presented as text rather than cards.

use dioxus::prelude::*;

use super::primitives::SectionHeader;
use crate::data::{NOTES, NOTES_SECTION};

/// Notes section for engineering decisions and tradeoffs.
#[component]
pub fn NotesSection() -> Element {
    rsx! {
        section {
            id: "notes",
            class: "scroll-mt-24 border-t border-hairline py-20 sm:py-28",
            div { class: "mx-auto max-w-[1200px] px-6 sm:px-8 lg:px-12",
                div { class: "grid gap-12 lg:grid-cols-[0.36fr_0.64fr] lg:gap-16",
                    SectionHeader {
                        title: NOTES_SECTION.title.to_string(),
                        intro: NOTES_SECTION.intro.to_string(),
                    }

                    div { class: "border-y border-hairline",
                        for note in NOTES {
                            article {
                                key: "{note.title}",
                                class: "border-b border-hairline py-8 last:border-0",
                                h3 { class: "font-display text-2xl leading-tight text-ink", "{note.title}" }
                                p { class: "mt-3 text-sm leading-relaxed text-muted", "{note.body}" }
                            }
                        }
                    }
                }
            }
        }
    }
}
