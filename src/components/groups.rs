//! Groups: a compact text list for Elezta and Osolo.

use dioxus::prelude::*;

use super::icons::{Icon, IconName};
use crate::data::Locale;
use crate::logos;

/// Ventures list, intentionally text-first rather than three equal cards.
#[component]
pub fn GroupsList() -> Element {
    let locale = use_context::<Locale>();

    rsx! {
        div { class: "border-y border-hairline",
            for group in locale.groups {
                article {
                    key: "{group.name}",
                    class: "grid gap-3 border-b border-hairline py-8 last:border-0 sm:grid-cols-[0.3fr_0.7fr] sm:gap-6",
                    div { class: "flex items-start gap-4",
                        if let Some(logo) = logos::for_group(group.name) {
                            span { class: "flex h-12 w-12 shrink-0 items-center justify-center overflow-hidden",
                                img {
                                    src: logo,
                                    alt: "",
                                    aria_hidden: "true",
                                    width: 48,
                                    height: 48,
                                    loading: "lazy",
                                    decoding: "async",
                                    class: "h-full w-full object-contain",
                                }
                            }
                        }
                        div {
                            h2 { class: "font-display text-2xl leading-tight text-ink", "{group.name}" }
                            p { class: "mt-1 text-sm text-muted", "{group.role}" }
                        }
                    }
                    div {
                        p { class: "text-sm leading-relaxed text-muted", "{group.summary}" }
                        if !group.links.is_empty() {
                            div { class: "mt-4 flex flex-wrap items-center gap-x-5 gap-y-2",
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
