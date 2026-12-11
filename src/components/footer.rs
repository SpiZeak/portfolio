//! Contact section and site footer: Osolo for consulting, a short list of
//! elsewhere links, and one attributed quote as a sign-off.

use dioxus::prelude::*;

use super::icons::{Icon, IconName};
use super::primitives::{ActionLink, ActionVariant, SectionHeader};
use crate::data::Locale;

/// Contact section and site footer.
#[component]
pub fn Footer() -> Element {
    let locale = use_context::<Locale>();
    let site = locale.site;
    let ui = locale.ui;
    let consulting = locale.consulting;
    rsx! {
        footer { class: "border-t border-hairline",
            section {
                id: "contact",
                class: "scroll-mt-24",
                "aria-labelledby": "contact-title",
                div { class: "mx-auto max-w-[1200px] px-6 py-20 sm:px-8 sm:py-28 lg:px-12",
                    div { class: "grid gap-12 lg:grid-cols-[0.36fr_0.64fr] lg:gap-16",
                        SectionHeader {
                            id: Some("contact-title".to_string()),
                            title: locale.connect_section.title.to_string(),
                            intro: locale.connect_section.intro.to_string(),
                        }

                        div { class: "border-y border-hairline",
                            div { class: "border-b border-hairline py-8",
                                p { class: "text-sm text-dim", "{ui.contact_consulting}" }
                                div { class: "mt-5 grid gap-5 sm:grid-cols-[0.28fr_0.72fr] sm:gap-6",
                                    div {
                                        h3 { class: "font-display text-2xl leading-tight text-ink",
                                            "{consulting.name}"
                                        }
                                        p { class: "mt-1 text-sm text-muted", "{consulting.role}" }
                                    }
                                    div {
                                        p { class: "text-sm leading-relaxed text-muted",
                                            "{consulting.summary}"
                                        }
                                        div { class: "mt-5 flex flex-col items-start gap-4",
                                            ActionLink {
                                                label: ui.discuss_with_osolo.to_string(),
                                                href: consulting.url.to_string(),
                                                variant: ActionVariant::Primary,
                                                new_tab_note: ui.opens_in_new_tab.to_string(),
                                            }
                                            div { class: "flex flex-wrap items-center gap-x-5 gap-y-2",
                                                a {
                                                    href: "mailto:{consulting.email}",
                                                    class: "inline-flex items-center gap-1.5 text-sm text-ink underline decoration-hairline underline-offset-4 transition-colors duration-150 hover:decoration-rust",
                                                    Icon { name: IconName::Mail, size: 15, class: "text-dim" }
                                                    "{consulting.email}"
                                                }
                                                a {
                                                    href: "{consulting.phone_href}",
                                                    class: "inline-flex items-center gap-1.5 text-sm text-ink underline decoration-hairline underline-offset-4 transition-colors duration-150 hover:decoration-rust",
                                                    Icon { name: IconName::Phone, size: 15, class: "text-dim" }
                                                    "{consulting.phone}"
                                                }
                                            }
                                        }
                                    }
                                }
                            }

                            div { class: "py-8",
                                p { class: "text-sm text-dim", "{ui.contact_elsewhere}" }
                                div { class: "mt-4 border-t border-hairline",
                                    for link in locale.connect_links {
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
                                                        class: "shrink-0 text-dim transition duration-150 group-hover:-translate-y-0.5 group-hover:translate-x-0.5 group-hover:text-rust",
                                                    }
                                                }
                                                span { class: "mt-1 block text-sm leading-relaxed text-muted",
                                                    "{link.description}"
                                                }
                                                span { class: "sr-only", " ({ui.opens_in_new_tab})" }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }

                    div { class: "mt-16 border-t border-hairline pt-8",
                        div { class: "flex flex-col gap-3 sm:flex-row sm:items-center sm:justify-between",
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
