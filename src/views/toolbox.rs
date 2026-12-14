//! Toolbox: the stack overview, technology deep dives, and notes.

use dioxus::prelude::*;

use crate::components::{
    Crumb, NotesList, PageHeader, PageMeta, SectionHeader, StackSection, TechnologyCards,
};
use crate::data::Locale;

#[component]
pub fn ToolboxPage() -> Element {
    let locale = use_context::<Locale>();
    let site = locale.site;
    let ui = locale.ui;

    rsx! {
        PageMeta {
            title: format!("{} | {}", locale.toolbox_section.title, site.name),
            description: locale.toolbox_section.intro.to_string(),
            path: "/notes".to_string(),
        }
        section {
            class: "page-in pb-20 pt-28 sm:pb-28 sm:pt-36",
            "aria-labelledby": "toolbox-title",
            div { class: "mx-auto max-w-[1200px] px-6 sm:px-8 lg:px-12",
                PageHeader {
                    id: Some("toolbox-title".to_string()),
                    title: locale.toolbox_section.title.to_string(),
                    intro: locale.toolbox_section.intro.to_string(),
                    breadcrumbs: vec![
                        Crumb::link(ui.home, "/"),
                        Crumb::current(locale.toolbox_section.title),
                    ],
                }

                StackSection {}
            }
        }

        section {
            class: "border-t border-hairline py-20 sm:py-28",
            "aria-labelledby": "deep-dives-title",
            div { class: "mx-auto max-w-[1200px] px-6 sm:px-8 lg:px-12",
                h2 {
                    id: "deep-dives-title",
                    class: "font-display text-4xl font-normal leading-[1.05] tracking-tight text-balance text-ink sm:text-5xl",
                    "{ui.deep_dives}"
                }
                p { class: "mt-3 max-w-xl text-sm leading-relaxed text-muted",
                    "{ui.deep_dives_intro}"
                }
                div { class: "mt-10",
                    TechnologyCards {}
                }
            }
        }

        section {
            id: "notes",
            class: "scroll-mt-24 border-t border-hairline py-20 sm:py-28",
            "aria-labelledby": "notes-title",
            div { class: "mx-auto max-w-[1200px] px-6 sm:px-8 lg:px-12",
                SectionHeader {
                    id: Some("notes-title".to_string()),
                    title: locale.notes_section.title.to_string(),
                    intro: locale.notes_section.intro.to_string(),
                }
                div { class: "mt-10",
                    NotesList { notes: locale.notes.to_vec() }
                }
            }
        }
    }
}
