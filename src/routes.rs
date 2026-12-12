//! Client-side routes and the shared page shell.
//!
//! Every section has its own route: the home page is a hub, work has an index
//! and one detail page per project, DevWP is a work item at `/work/devwp`, and
//! ventures, the toolbox, technology pages, about, and contact render as
//! standalone pages. The shell recomputes canonical and alternate URLs from the
//! current route so the language link follows the page.
//!
//! The `unreachable_code` allowance covers a false positive in the 0.8 alpha
//! `Routable` derive for the catch-all route.

#![allow(unreachable_code)]

use dioxus::prelude::*;

use crate::components::{Footer, Navbar};
use crate::data::Locale;
use crate::site_urls;
use crate::views::{
    AboutPage, ContactPage, DevWpPage, Home, NotFound, NotePage, ProjectPage, TechnologyPage,
    ToolboxPage, VenturesPage, WorkIndex,
};

#[derive(Routable, Clone, PartialEq, Debug)]
pub enum Route {
    #[layout(Shell)]
    #[route("/")]
    Home {},
    #[route("/work")]
    WorkIndex {},
    #[route("/work/devwp")]
    DevWpPage {},
    #[route("/work/:slug")]
    ProjectPage { slug: String },
    #[route("/ventures")]
    VenturesPage {},
    #[route("/notes")]
    ToolboxPage {},
    #[route("/notes/:id")]
    NotePage { id: String },
    #[route("/stack/:slug")]
    TechnologyPage { slug: String },
    #[route("/about")]
    AboutPage {},
    #[route("/contact")]
    ContactPage {},
    #[route("/:..segments")]
    NotFound { segments: Vec<String> },
}

/// Fixed navigation, main landmark, and footer shared by every page.
#[component]
pub fn Shell() -> Element {
    let locale = use_context::<Locale>();
    let route = use_route::<Route>();
    let urls = site_urls::resolve_for_lang(&route.to_string(), locale.lang);
    let router = dioxus::router::router();

    // The SPA keeps the previous scroll position across route changes.
    use_effect(move || {
        let _: Route = router.current();
        #[cfg(target_arch = "wasm32")]
        if let Some(window) = web_sys::window() {
            window.scroll_to_with_x_and_y(0.0, 0.0);
        }
    });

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
