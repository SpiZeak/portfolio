//! Groups: a compact text list for Elezta, Trewhitt, and Osolo.

use dioxus::prelude::*;

use super::icons::{Icon, IconName};
use super::primitives::SectionHeader;
use crate::data::Locale;

/// Groups section, intentionally text-first rather than three equal cards.
#[component]
pub fn GroupsSection() -> Element {
    let locale = use_context::<Locale>();
    rsx! {
        section {
            id: "{locale.groups_section.id}",
            class: "scroll-mt-24 border-t border-hairline py-20 sm:py-28",
            div { class: "mx-auto max-w-[1200px] px-6 sm:px-8 lg:px-12",
                div { class: "grid gap-12 lg:grid-cols-[0.36fr_0.64fr] lg:gap-16",
                    SectionHeader {
                        title: locale.groups_section.title.to_string(),
                        intro: locale.groups_section.intro.to_string(),
                    }

                    div { class: "border-y border-hairline",
                        for group in locale.groups {
                            article {
                                key: "{group.name}",
                                class: "grid gap-3 border-b border-hairline py-8 last:border-0 sm:grid-cols-[0.3fr_0.7fr] sm:gap-6",
                                div {
                                    h3 { class: "font-display text-2xl leading-tight text-ink", "{group.name}" }
                                    p { class: "mt-1 text-sm text-muted", "{group.role}" }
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
        }
    }
}
