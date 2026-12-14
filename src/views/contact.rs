//! Contact page: consulting through Osolo and elsewhere links.

use dioxus::prelude::*;

use crate::components::{ActionLink, ActionVariant, Crumb, Icon, IconName, PageHeader, PageMeta};
use crate::data::Locale;

#[component]
pub fn ContactPage() -> Element {
    let locale = use_context::<Locale>();
    let site = locale.site;
    let ui = locale.ui;
    let consulting = locale.consulting;

    rsx! {
        PageMeta {
            title: format!("{} | {}", locale.connect_section.title, site.name),
            description: locale.connect_section.intro.to_string(),
            path: "/contact".to_string(),
        }
        section {
            class: "page-in pb-20 pt-28 sm:pb-28 sm:pt-36",
            "aria-labelledby": "contact-title",
            div { class: "mx-auto max-w-[1200px] px-6 sm:px-8 lg:px-12",
                div { class: "grid gap-12 lg:grid-cols-[0.36fr_0.64fr] lg:gap-16",
                    PageHeader {
                        id: Some("contact-title".to_string()),
                        title: locale.connect_section.title.to_string(),
                        intro: locale.connect_section.intro.to_string(),
                        breadcrumbs: vec![
                            Crumb::link(ui.home, "/"),
                            Crumb::current(locale.connect_section.title),
                        ],
                    }

                    div { class: "border-y border-hairline",
                        div { class: "border-b border-hairline py-8",
                            p { class: "text-sm text-dim", "{ui.support}" }
                            a {
                                href: "mailto:{site.email}",
                                class: "mt-4 inline-flex items-center gap-1.5 text-sm text-ink underline decoration-hairline underline-offset-4 transition-colors duration-150 hover:decoration-rust",
                                Icon { name: IconName::Mail, size: 15, class: "text-dim" }
                                "{site.email}"
                            }
                        }

                        div { class: "border-b border-hairline py-8",
                            p { class: "text-sm text-dim", "{ui.contact_consulting}" }
                            div { class: "mt-5 grid gap-5 sm:grid-cols-[0.28fr_0.72fr] sm:gap-6",
                                div {
                                    h2 { class: "font-display text-2xl leading-tight text-ink",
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
            }
        }
    }
}
