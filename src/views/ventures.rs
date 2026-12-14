//! Ventures page: Elezta and Osolo.

use dioxus::prelude::*;

use crate::components::{Crumb, GroupsList, PageHeader, PageMeta};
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
            }
        }
    }
}
