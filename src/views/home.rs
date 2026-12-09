use dioxus::prelude::*;

use crate::components::{
    DevWpSpotlight, GroupsSection, Hero, NotesSection, ProjectsGrid, StackSection,
};

/// The single home view. `App` wraps this in the `main` landmark.
#[component]
pub fn Home() -> Element {
    rsx! {
        Hero {}
        DevWpSpotlight {}
        GroupsSection {}
        ProjectsGrid {}
        NotesSection {}
        StackSection {}
    }
}
