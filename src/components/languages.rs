//! Language coverage bar and hover tooltips for a project.

use dioxus::prelude::*;

use crate::data::Locale;
use crate::languages;

/// Slim stacked bar with a tooltip and a dominant-language hint. Renders
/// nothing for projects without a measured codebase.
#[component]
pub fn LanguageCoverage(slug: String) -> Element {
    let locale = use_context::<Locale>();
    let ui = locale.ui;
    let mut hovered = use_signal(|| None::<usize>);
    let mut pinned = use_signal(|| None::<usize>);
    let Some(shares) = languages::for_slug(&slug) else {
        return rsx! {};
    };
    let active = hovered().or(pinned());
    let top = shares[0];
    let summary = shares
        .iter()
        .map(|share| format!("{} {}%", share.label(locale.lang), share.percent))
        .collect::<Vec<_>>()
        .join(", ");
    let aria = format!("{}: {}", ui.language_coverage, summary);
    let count = shares.len();
    let tooltip_class = move |index: usize, visible: bool| {
        let align = if index == 0 {
            "left-0"
        } else if index + 1 == count {
            "right-0"
        } else {
            "left-1/2 -translate-x-1/2"
        };
        let state = if visible { "opacity-100" } else { "opacity-0" };
        format!(
            "pointer-events-none absolute bottom-full -mb-1 z-20 whitespace-nowrap border border-hairline bg-void px-2 py-1 text-[11px] text-ink transition-opacity duration-150 motion-reduce:transition-none {align} {state}"
        )
    };

    rsx! {
        span { class: "mt-3 flex items-center gap-3",
            span {
                class: "relative flex h-4 w-full max-w-[14rem] items-center",
                role: "group",
                aria_label: "{aria}",
                span {
                    class: "absolute inset-x-0 top-1/2 h-1 -translate-y-1/2 bg-hairline/40",
                    aria_hidden: "true",
                }
                for (index, share) in shares.iter().enumerate() {
                    span {
                        key: "{share.label(locale.lang)}",
                        class: "relative flex h-4 min-w-0 cursor-default items-center",
                        style: "width: {share.percent}%;",
                        r#tabindex: "0",
                        role: "img",
                        aria_label: "{share.label(locale.lang)} {share.percent}%",
                        onmouseenter: move |_| hovered.set(Some(index)),
                        onmouseleave: move |_| hovered.set(None),
                        onfocus: move |_| pinned.set(Some(index)),
                        onblur: move |_| {
                            if pinned() == Some(index) {
                                pinned.set(None);
                            }
                        },
                        onclick: move |event| {
                            event.prevent_default();
                            event.stop_propagation();
                            pinned.set(Some(index));
                        },
                        onkeydown: move |event| {
                            if event.key() == Key::Named(NamedKey::Escape) {
                                event.prevent_default();
                                pinned.set(None);
                                hovered.set(None);
                            }
                        },
                        span {
                            class: if active == Some(index) {
                                "block h-1 w-full opacity-100 transition-opacity duration-150 motion-reduce:transition-none"
                            } else {
                                "block h-1 w-full opacity-80 transition-opacity duration-150 motion-reduce:transition-none"
                            },
                            style: "background-color: {languages::color(*share)};",
                        }
                        span {
                            class: "{tooltip_class(index, active == Some(index))}",
                            aria_hidden: "true",
                            "{share.label(locale.lang)} {share.percent}%"
                        }
                    }
                }
            }
            span { class: "shrink-0 text-[11px] text-dim/80",
                "{top.label(locale.lang)} {top.percent}%"
            }
        }
    }
}
