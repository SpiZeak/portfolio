//! Groups: the ventures page. One long-form row per company with its facts,
//! focus areas, related work, and links.

use dioxus::prelude::*;

use super::icons::{Icon, IconName};
use crate::data::Locale;
use crate::logos;

/// Ventures list: text-first rows rather than equal cards.
#[component]
pub fn GroupsList() -> Element {
    let locale = use_context::<Locale>();
    let ui = locale.ui;

    rsx! {
        div { class: "border-y border-hairline",
            for group in locale.groups {
                article {
                    key: "{group.name}",
                    class: "grid gap-8 border-b border-hairline py-10 last:border-0 sm:py-14 lg:grid-cols-[0.34fr_0.66fr] lg:gap-16",
                    header {
                        div { class: "flex items-start gap-4",
                            if let Some(logo) = logos::for_group(group.name) {
                                span { class: "flex h-14 w-14 shrink-0 items-center justify-center overflow-hidden",
                                    img {
                                        src: logo,
                                        alt: "",
                                        aria_hidden: "true",
                                        width: 56,
                                        height: 56,
                                        loading: "lazy",
                                        decoding: "async",
                                        class: "h-full w-full object-contain",
                                    }
                                }
                            }
                            div {
                                h2 { class: "font-display text-3xl leading-tight text-ink", "{group.name}" }
                                p { class: "mt-1 text-sm text-muted", "{group.role}" }
                            }
                        }
                        dl { class: "mt-8 border-t border-hairline",
                            for fact in group.facts {
                                div {
                                    key: "{fact.label}",
                                    class: "grid grid-cols-[0.42fr_0.58fr] gap-4 border-b border-hairline py-3",
                                    dt { class: "text-xs text-dim", "{fact.label}" }
                                    dd { class: "text-sm text-ink", "{fact.value}" }
                                }
                            }
                        }
                    }

                    div {
                        p { class: "max-w-2xl text-base leading-relaxed text-ink", "{group.summary}" }
                        p { class: "mt-4 max-w-2xl text-sm leading-relaxed text-muted",
                            "{group.description}"
                        }

                        div { class: "mt-8",
                            h3 { class: "text-xs uppercase tracking-[0.18em] text-dim",
                                "{ui.focus_areas}"
                            }
                            ul { class: "mt-3 grid gap-2 sm:grid-cols-2 sm:gap-x-8",
                                for item in group.focus {
                                    li {
                                        key: "{item}",
                                        class: "flex items-start gap-2.5 text-sm leading-relaxed text-muted",
                                        Icon { name: IconName::Check, size: 15, class: "mt-0.5 text-rust" }
                                        span { "{item}" }
                                    }
                                }
                            }
                        }

                        div { class: "mt-8",
                            h3 { class: "text-xs uppercase tracking-[0.18em] text-dim",
                                "{ui.related_work}"
                            }
                            div { class: "mt-3 flex flex-wrap items-center gap-x-6 gap-y-2",
                                for link in group.related {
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

                        if !group.links.is_empty() {
                            div { class: "mt-8 flex flex-wrap items-center gap-x-5 gap-y-2 border-t border-hairline pt-5",
                                for link in group.links {
                                    a {
                                        key: "{link.href}",
                                        href: "{link.href}",
                                        target: "_blank",
                                        rel: "noopener noreferrer",
                                        class: "group inline-flex items-center gap-1.5 text-sm text-ink underline decoration-hairline underline-offset-4 transition-colors duration-150 hover:decoration-rust",
                                        span { "{link.label}" }
                                        Icon {
                                            name: IconName::ArrowUpRight,
                                            size: 13,
                                            class: "text-dim transition-colors duration-150 group-hover:text-rust",
                                        }
                                        span { class: "sr-only", " ({ui.opens_in_new_tab})" }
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
