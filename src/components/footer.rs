//! Site footer: one compact row with navigation, source, and support links.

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
            div { class: "mx-auto flex max-w-[1200px] flex-col gap-6 px-6 py-10 sm:flex-row sm:flex-wrap sm:items-center sm:justify-between sm:gap-x-10 sm:px-8 lg:grid lg:grid-cols-[1fr_auto_1fr] lg:px-12 lg:py-12",
                Link {
                    to: "/",
                    class: "flex items-baseline gap-3",
                    span { class: "font-display text-xl leading-none text-ink", "{site.name}" }
                    span { class: "text-xs text-dim", "{site.handle}" }
                }
                nav {
                    aria_label: ui.primary_nav,
                    class: "flex flex-wrap items-center gap-x-5 gap-y-2",
                    for link in locale.nav_links {
                        Link {
                            key: "{link.href}",
                            to: link.href,
                            class: "text-sm text-muted transition-colors duration-150 hover:text-ink",
                            "{link.label}"
                        }
                    }
                }
                div { class: "flex flex-wrap items-center gap-x-5 gap-y-2 lg:justify-self-end",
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
    }
}
