//! Notes index: every write-up in one list.

use dioxus::prelude::*;

use crate::components::{Crumb, NotesList, PageHeader, PageMeta};
use crate::data::Locale;

#[component]
pub fn NotesIndex() -> Element {
    let locale = use_context::<Locale>();
    let site = locale.site;
    let ui = locale.ui;

    rsx! {
        PageMeta {
            title: format!(
                "{} | Rust, Dioxus & WordPress | {}",
                locale.notes_section.title, site.name
            ),
            description: locale.notes_section.intro.to_string(),
            path: "/notes".to_string(),
        }
        section {
            class: "page-in pb-20 pt-28 sm:pb-28 sm:pt-36",
            "aria-labelledby": "notes-title",
            div { class: "mx-auto max-w-[1200px] px-6 sm:px-8 lg:px-12",
                PageHeader {
                    id: Some("notes-title".to_string()),
                    title: locale.notes_section.title.to_string(),
                    intro: locale.notes_section.intro.to_string(),
                    breadcrumbs: vec![
                        Crumb::link(ui.home, "/"),
                        Crumb::current(locale.notes_section.title),
                    ],
                }
                div { class: "mt-12",
                    NotesList { notes: locale.notes.to_vec() }
                }
            }
        }
    }
}
