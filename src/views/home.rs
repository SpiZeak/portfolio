use dioxus::prelude::*;

use crate::components::{
    ActionLink, ActionVariant, Hero, Icon, IconName, NotesList, PageMeta, ProjectList,
    SectionHeader,
};
use crate::data::Locale;

/// The home view: a hub that introduces the work and links to the deeper pages.
/// `Shell` wraps this in the `main` landmark.
#[component]
pub fn Home() -> Element {
    let locale = use_context::<Locale>();
    let site = locale.site;
    let ui = locale.ui;
    let mut projects = locale.projects.to_vec();
    let devwp_index = projects.len().min(1);
    projects.insert(devwp_index, *locale.devwp_project);

    rsx! {
        PageMeta {
            title: site.meta_title.to_string(),
            description: site.meta_description.to_string(),
            path: "/".to_string(),
        }
        Hero {}

        section {
            id: "work",
            "aria-labelledby": "work-heading",
            class: "border-t border-hairline py-20 sm:py-28",
            div { class: "mx-auto max-w-[1200px] px-6 sm:px-8 lg:px-12",
                SectionHeader {
                    id: Some("work-heading".to_string()),
                    title: locale.projects_section.title.to_string(),
                    intro: locale.projects_section.intro.to_string(),
                }
                ProjectList {
                    projects,
                    limit: Some(4),
                    show_all_link: true,
                    show_result: false,
                    show_subtitle: false,
                    show_status: false,
                }
            }
        }

        section { id: "notes", "aria-labelledby": "notes-heading", class: "border-t border-hairline py-20 sm:py-28",
            div { class: "mx-auto max-w-[1200px] px-6 sm:px-8 lg:px-12",
                SectionHeader {
                    id: Some("notes-heading".to_string()),
                    title: locale.notes_section.title.to_string(),
                    intro: locale.notes_section.intro.to_string(),
                }
                div { class: "mt-10",
                    NotesList {
                        notes: locale.notes.to_vec(),
                        limit: Some(3),
                        show_all_link: true,
                    }
                }
            }
        }

        section { id: "connect", "aria-labelledby": "connect-heading", class: "border-t border-hairline py-20 sm:py-28",
            div { class: "mx-auto max-w-[1200px] px-6 sm:px-8 lg:px-12",
                div { class: "grid gap-12 lg:grid-cols-[0.36fr_0.64fr] lg:gap-16",
                    SectionHeader {
                        id: Some("connect-heading".to_string()),
                        title: locale.connect_section.title.to_string(),
                        intro: locale.connect_section.intro.to_string(),
                    }
                    div { class: "border-y border-hairline py-8",
                        p { class: "text-xs uppercase tracking-[0.18em] text-dim", "{ui.email}" }
                        a {
                            href: "mailto:{site.email}",
                            class: "mt-3 inline-flex items-center gap-1.5 text-sm text-ink underline decoration-hairline underline-offset-4 transition-colors duration-150 hover:decoration-rust",
                            Icon { name: IconName::Mail, size: 15, class: "text-dim" }
                            "{site.email}"
                        }
                        p { class: "mt-6 text-xs uppercase tracking-[0.18em] text-dim", "{ui.contact_consulting}" }
                        div { class: "mt-3",
                            ActionLink {
                                label: ui.discuss_with_osolo.to_string(),
                                href: locale.consulting.url.to_string(),
                                variant: ActionVariant::Primary,
                                new_tab_note: ui.opens_in_new_tab.to_string(),
                            }
                        }
                    }
                }
            }
        }
    }
}
