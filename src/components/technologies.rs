//! Technology cards: the two deep dives on the toolbox page.

use dioxus::prelude::*;

use super::icons::{Icon, IconName};
use crate::data::Locale;

/// Rust and WordPress cards, each linking to its own page.
#[component]
pub fn TechnologyCards() -> Element {
    let locale = use_context::<Locale>();
    let ui = locale.ui;

    rsx! {
        div { class: "grid gap-6 sm:grid-cols-2",
            for technology in locale.technologies {
                Link {
                    key: "{technology.slug}",
                    to: format!("/stack/{}", technology.slug),
                    class: "group block border border-hairline bg-panel p-6 transition-colors duration-150 hover:border-rust sm:p-8",
                    div { class: "flex items-center justify-between gap-4",
                        span { class: "grid h-12 w-12 place-items-center border border-hairline font-display text-2xl leading-none text-ink",
                            "{technology.monogram}"
                        }
                        span { class: "text-xs uppercase tracking-[0.18em] text-dim",
                            "{technology.eyebrow}"
                        }
                    }
                    h3 { class: "mt-6 font-display text-3xl leading-tight text-ink transition-colors duration-150 group-hover:text-rust",
                        "{technology.name}"
                    }
                    p { class: "mt-2 max-w-md text-sm leading-relaxed text-muted",
                        "{technology.tagline}"
                    }
                    span { class: "mt-6 inline-flex items-center gap-2 text-sm text-ink",
                        "{ui.read_more}"
                        Icon {
                            name: IconName::ArrowRight,
                            size: 15,
                            class: "text-dim transition-transform duration-150 group-hover:translate-x-0.5 group-hover:text-rust",
                        }
                    }
                }
            }
        }
    }
}
