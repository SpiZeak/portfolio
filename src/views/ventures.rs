//! Ventures page: Elezta and Osolo.

use dioxus::prelude::*;

use crate::components::{
    ActionLink, ActionVariant, Crumb, GroupsList, Icon, IconName, PageHeader, PageMeta,
};
use crate::data::Locale;

#[component]
pub fn VenturesPage() -> Element {
    let locale = use_context::<Locale>();
    let site = locale.site;
    let ui = locale.ui;

    rsx! {
        PageMeta {
            title: format!(
                "{} | Elezta & Osolo | {}",
                locale.groups_section.title, site.name
            ),
            description: locale.groups_section.intro.to_string(),
            path: "/ventures".to_string(),
        }
        section {
            class: "page-in pb-20 pt-28 sm:pb-28 sm:pt-36",
            "aria-labelledby": "ventures-title",
            div { class: "mx-auto max-w-[1200px] px-6 sm:px-8 lg:px-12",
                PageHeader {
                    id: Some("ventures-title".to_string()),
                    title: locale.groups_section.title.to_string(),
                    intro: locale.groups_section.intro.to_string(),
                    breadcrumbs: vec![
                        Crumb::link(ui.home, "/"),
                        Crumb::current(locale.groups_section.title),
                    ],
                }
                div { class: "mt-12",
                    GroupsList {}
                }

                div { class: "mt-16 grid gap-8 border-t border-hairline pt-10 lg:grid-cols-[0.34fr_0.66fr] lg:gap-16",
                    div {
                        h2 { class: "font-display text-2xl leading-tight text-ink",
                            "{ui.contact_consulting}"
                        }
                        p { class: "mt-3 max-w-xl text-sm leading-relaxed text-muted",
                            "{locale.consulting.summary}"
                        }
                    }
                    div { class: "flex flex-col items-start gap-4",
                        ActionLink {
                            label: ui.discuss_with_osolo.to_string(),
                            href: locale.consulting.url.to_string(),
                            variant: ActionVariant::Primary,
                            new_tab_note: ui.opens_in_new_tab.to_string(),
                        }
                        div { class: "flex flex-wrap items-center gap-x-5 gap-y-2",
                            a {
                                href: "mailto:{locale.consulting.email}",
                                class: "inline-flex items-center gap-1.5 text-sm text-ink underline decoration-hairline underline-offset-4 transition-colors duration-150 hover:decoration-rust",
                                Icon { name: IconName::Mail, size: 15, class: "text-dim" }
                                "{locale.consulting.email}"
                            }
                            a {
                                href: "{locale.consulting.phone_href}",
                                class: "inline-flex items-center gap-1.5 text-sm text-ink underline decoration-hairline underline-offset-4 transition-colors duration-150 hover:decoration-rust",
                                Icon { name: IconName::Phone, size: 15, class: "text-dim" }
                                "{locale.consulting.phone}"
                            }
                        }
                    }
                }
            }
        }
    }
}
