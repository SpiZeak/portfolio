//! Site footer: compact navigation, source and support links, and one
//! attributed quote as a sign-off.

use dioxus::prelude::*;

use super::icons::{Icon, IconName};
use crate::data::Locale;

/// Shared footer. Contact details live on `/contact`.
#[component]
pub fn Footer() -> Element {
    let locale = use_context::<Locale>();
    let site = locale.site;
    let ui = locale.ui;
    rsx! {
        footer { class: "border-t border-hairline",
            div { class: "mx-auto max-w-[1200px] px-6 py-12 sm:px-8 lg:px-12",
                div { class: "flex flex-col gap-6 sm:flex-row sm:items-baseline sm:justify-between",
                    a { href: "/", class: "flex items-baseline gap-3",
                        span { class: "font-display text-xl leading-none text-ink", "{site.name}" }
                        span { class: "text-xs text-dim", "{site.handle}" }
                    }
                    nav {
                        aria_label: ui.primary_nav,
                        class: "flex flex-wrap items-center gap-x-5 gap-y-2",
                        for link in locale.nav_links {
                            a {
                                key: "{link.href}",
                                href: "{link.href}",
                                class: "text-sm text-muted transition-colors duration-150 hover:text-ink",
                                "{link.label}"
                            }
                        }
                    }
                }

                div { class: "mt-10 flex flex-col gap-3 border-t border-hairline pt-8 sm:flex-row sm:items-center sm:justify-between",
                    p { class: "text-sm text-muted", "{site.footer_note}" }
                    div { class: "flex flex-wrap items-center gap-x-5 gap-y-2",
                        a {
                            href: "{site.kofi_url}",
                            target: "_blank",
                            rel: "noopener noreferrer",
                            class: "inline-flex items-center gap-1.5 text-sm text-muted transition-colors duration-150 hover:text-rust",
                            Icon { name: IconName::Coffee, size: 15 }
                            "{ui.support_on_kofi}"
                            span { class: "sr-only", " ({ui.opens_in_new_tab})" }
                        }
                        a {
                            href: "{site.github_url}",
                            target: "_blank",
                            rel: "noopener noreferrer",
                            class: "text-sm text-muted underline decoration-hairline underline-offset-4 transition-colors duration-150 hover:text-ink hover:decoration-rust",
                            "{ui.source_on_github}"
                            span { class: "sr-only", " ({ui.opens_in_new_tab})" }
                        }
                    }
                }
            }

            div { class: "mx-auto max-w-[1200px] px-6 pb-16 sm:px-8 sm:pb-20 lg:px-12",
                blockquote { class: "max-w-2xl border-t border-hairline pt-8",
                    p { class: "font-display text-xl italic leading-snug text-ink", "“{site.motto}”" }
                    cite { class: "mt-2 block text-sm not-italic text-dim", "{site.motto_author}" }
                }
            }
        }
    }
}
