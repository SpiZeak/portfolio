//! Notes: short technical write-ups, presented as text rather than cards.

use dioxus::prelude::*;

use super::icons::{Icon, IconName};
use super::primitives::ActionLink;
use crate::data::{Locale, Note};

/// A list of notes. The home page shows a short preview, while `/notes` shows
/// every note. Each row links to its own page.
#[component]
pub fn NotesList(
    notes: Vec<Note>,
    #[props(default)] limit: Option<usize>,
    #[props(default = false)] show_all_link: bool,
) -> Element {
    let locale = use_context::<Locale>();
    let ui = locale.ui;
    let mut notes = notes;
    notes.sort_by(|a, b| b.published.cmp(a.published));
    let total = notes.len();
    let visible = match limit {
        Some(limit) => notes.iter().take(limit).copied().collect::<Vec<_>>(),
        None => notes,
    };

    rsx! {
        div { class: "border-y border-hairline",
            for note in visible {
                Link {
                    key: "{note.id}",
                    to: format!("/notes/{}", note.id),
                    class: "group flex items-start justify-between gap-6 border-b border-hairline py-6 last:border-0",
                    span { class: "min-w-0",
                        h3 { class: "block font-display text-2xl leading-tight text-ink transition-colors duration-150 group-hover:text-rust",
                            "{note.title}"
                        }
                        span { class: "mt-1 block text-sm leading-relaxed text-muted",
                            "{note.summary}"
                        }
                        time { class: "mt-2 block text-xs text-dim", datetime: "{note.published}",
                            "{note.published}"
                        }
                    }
                    Icon {
                        name: IconName::ArrowRight,
                        size: 18,
                        class: "mt-1 shrink-0 text-dim transition-transform duration-150 group-hover:translate-x-0.5 group-hover:text-rust",
                    }
                }
            }
        }

        if show_all_link {
            div { class: "mt-8",
                ActionLink {
                    label: format!("{} ({total})", ui.all_notes),
                    href: "/notes".to_string(),
                }
            }
        }
    }
}
