use dioxus::prelude::*;

use crate::components::{
    DevWpSpotlight, GroupsSection, Hero, NotesSection, PageMeta, ProjectList, SectionHeader,
    StackSection, TemplateSection,
};
use crate::data::Locale;

/// The home view. `Shell` wraps this in the `main` landmark.
#[component]
pub fn Home() -> Element {
    let locale = use_context::<Locale>();
    let site = locale.site;
    rsx! {
        PageMeta {
            title: format!("{} | {}", site.name, site.role),
            description: site.subheadline.to_string(),
            path: "/".to_string(),
        }
        Hero {}
        DevWpSpotlight {}
        GroupsSection {}
        section {
            id: "work",
            class: "scroll-mt-24 border-t border-hairline py-20 sm:py-28",
            div { class: "mx-auto max-w-[1200px] px-6 sm:px-8 lg:px-12",
                SectionHeader {
                    title: locale.projects_section.title.to_string(),
                    intro: locale.projects_section.intro.to_string(),
                }
                ProjectList {
                    projects: locale.projects.to_vec(),
                    limit: Some(5),
                    show_all_link: true,
                }
            }
        }
        TemplateSection {}
        NotesSection {}
        StackSection {}
    }
}
