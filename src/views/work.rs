//! Work index: every project with category filters.

use dioxus::prelude::*;

use crate::components::{Breadcrumbs, Crumb, PageMeta, ProjectList, TemplateSection};
use crate::data::Locale;

#[component]
pub fn WorkIndex() -> Element {
    let locale = use_context::<Locale>();
    let site = locale.site;
    let mut projects = vec![*locale.devwp_project];
    projects.extend_from_slice(locale.projects);

    rsx! {
        PageMeta {
            title: format!(
                "{} | Rust, Dioxus & WordPress | {}",
                locale.projects_section.title, site.name
            ),
            description: locale.projects_section.intro.to_string(),
            path: "/work".to_string(),
        }
        section {
            id: "work",
            class: "page-in pb-20 pt-28 sm:pb-28 sm:pt-36",
            div { class: "mx-auto max-w-[1200px] px-6 sm:px-8 lg:px-12",
                Breadcrumbs {
                    items: vec![
                        Crumb::link(locale.ui.home, "/"),
                        Crumb::current(locale.projects_section.title),
                    ],
                }
                header { class: "mt-8 max-w-2xl",
                    h1 { class: "font-display text-4xl font-normal leading-[1.05] tracking-tight text-balance text-ink sm:text-5xl",
                        "{locale.projects_section.title}"
                    }
                    p { class: "mt-5 max-w-xl text-base leading-relaxed text-muted",
                        "{locale.projects_section.intro}"
                    }
                }
                ProjectList {
                    projects,
                    show_filters: true,
                    show_result: false,
                    show_subtitle: false,
                    show_status: false,
                }
            }
        }
        TemplateSection {}
    }
}
