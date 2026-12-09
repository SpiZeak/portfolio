//! Contact footer: plain link list, footer note, and one attributed quote.

use dioxus::prelude::*;

use super::icons::{Icon, IconName};
use super::primitives::SectionHeader;
use crate::data::{CONNECT_LINKS, CONNECT_SECTION, SITE};

/// Contact section and site footer.
#[component]
pub fn Footer() -> Element {
    rsx! {
        footer {
            id: "contact",
            class: "scroll-mt-24 border-t border-hairline",
            div { class: "mx-auto max-w-[1200px] px-6 py-20 sm:px-8 sm:py-28 lg:px-12",
                div { class: "grid gap-12 lg:grid-cols-[0.36fr_0.64fr] lg:gap-16",
                    SectionHeader {
                        title: CONNECT_SECTION.title.to_string(),
                        intro: CONNECT_SECTION.intro.to_string(),
                    }

                    div { class: "border-y border-hairline",
                        for link in CONNECT_LINKS {
                            a {
                                key: "{link.label}",
                                href: "{link.href}",
                                target: "_blank",
                                rel: "noopener noreferrer",
                                class: "group grid gap-2 border-b border-hairline py-5 last:border-0 sm:grid-cols-[0.28fr_0.72fr] sm:gap-6",
                                span { class: "text-sm text-dim", "{link.label}" }
                                div {
                                    div { class: "flex items-baseline justify-between gap-4",
                                        span { class: "text-base text-ink transition-colors duration-150 group-hover:text-rust",
                                            "{link.handle}"
                                        }
                                        Icon {
                                            name: IconName::ArrowUpRight,
                                            size: 15,
                                            class: "shrink-0 text-dim transition-colors duration-150 group-hover:text-rust",
                                        }
                                    }
                                    span { class: "mt-1 block text-sm leading-relaxed text-muted", "{link.description}" }
                                }
                            }
                        }
                    }
                }

                div { class: "mt-16 border-t border-hairline pt-8",
                    div { class: "flex flex-col gap-3 sm:flex-row sm:items-center sm:justify-between",
                        p { class: "text-sm text-muted", "{SITE.footer_note}" }
                        a {
                            href: "{SITE.github_url}",
                            target: "_blank",
                            rel: "noopener noreferrer",
                            class: "text-sm text-muted underline decoration-hairline underline-offset-4 transition-colors duration-150 hover:text-ink hover:decoration-rust",
                            "Source on GitHub"
                        }
                    }
                    blockquote { class: "mt-8 max-w-2xl",
                        p { class: "font-display text-xl italic leading-snug text-ink", "“{SITE.motto}”" }
                        cite { class: "mt-2 block text-sm not-italic text-dim", "{SITE.motto_author}" }
                    }
                }
            }
        }
    }
}
