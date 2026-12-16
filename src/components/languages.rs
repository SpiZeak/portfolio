//! Language coverage bar and legend for a project.

use dioxus::prelude::*;

use crate::data::Locale;
use crate::languages;

/// Slim stacked bar plus a percentage legend. Renders nothing for projects
/// without a measured codebase.
#[component]
pub fn LanguageCoverage(slug: String, #[props(default = false)] with_label: bool) -> Element {
    let locale = use_context::<Locale>();
    let ui = locale.ui;
    let Some(shares) = languages::for_slug(&slug) else {
        return rsx! {};
    };
    let summary = shares
        .iter()
        .map(|share| format!("{} {}%", share.label(locale.lang), share.percent))
        .collect::<Vec<_>>()
        .join(", ");
    let aria = format!("{}: {}", ui.language_coverage, summary);

    rsx! {
        span { class: "mt-5 block max-w-md",
            if with_label {
                span { class: "block text-xs uppercase tracking-[0.18em] text-dim",
                    "{ui.language_coverage}"
                }
            }
            span {
                class: if with_label {
                    "mt-3 flex h-1.5 w-full overflow-hidden bg-hairline/60"
                } else {
                    "flex h-1.5 w-full overflow-hidden bg-hairline/60"
                },
                role: "img",
                aria_label: "{aria}",
                for share in shares.iter() {
                    span {
                        key: "{share.label(locale.lang)}",
                        class: "block h-full",
                        style: "width: {share.percent}%; background-color: {languages::color(*share)};",
                    }
                }
            }
            span { class: "mt-2 flex flex-wrap gap-x-3 gap-y-1 text-xs text-dim",
                for share in shares.iter() {
                    span {
                        key: "{share.label(locale.lang)}",
                        class: "inline-flex items-center gap-1.5",
                        span {
                            class: "h-2 w-2 shrink-0",
                            style: "background-color: {languages::color(*share)};",
                            aria_hidden: "true",
                        }
                        "{share.label(locale.lang)} {share.percent}%"
                    }
                }
            }
        }
    }
}
