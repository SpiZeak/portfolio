//! Client-side routes and the shared page shell.
//!
//! The home page keeps the anchor-based sections. Work has its own index and
//! one detail page per project. The shell recomputes canonical and alternate
//! URLs from the current route so the language link follows the page.
//!
//! The `unreachable_code` allowance covers a false positive in the 0.8 alpha
//! `Routable` derive for the catch-all route.

#![allow(unreachable_code)]

use dioxus::prelude::*;

use crate::components::{Footer, Navbar};
use crate::data::Locale;
use crate::site_urls;
use crate::views::{AboutPage, Home, NotFound, ProjectPage, WorkIndex};

#[derive(Routable, Clone, PartialEq, Debug)]
pub enum Route {
    #[layout(Shell)]
    #[route("/")]
    Home {},
    #[route("/work")]
    WorkIndex {},
    #[route("/work/:slug")]
    ProjectPage { slug: String },
    #[route("/about")]
    AboutPage {},
    #[route("/:..segments")]
    NotFound { segments: Vec<String> },
}

/// Fixed navigation, main landmark, and footer shared by every page.
#[component]
pub fn Shell() -> Element {
    let locale = use_context::<Locale>();
    let route = use_route::<Route>();
    let urls = site_urls::resolve_for_lang(&route.to_string(), locale.lang);

    rsx! {
        Navbar {
            alternate_url: urls.alternate,
            alternate_label: urls.alternate_label.to_string(),
            alternate_language: urls.alternate_language.to_string(),
        }
        main { id: "content", Outlet::<Route> {} }
        Footer {}
    }
}
