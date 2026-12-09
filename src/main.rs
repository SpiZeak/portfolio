//! Single-page founder hub for Max Trewhitt (SpiZeak).
//!
//! The app is a hash-anchored document: a fixed navbar, the home view in a
//! `main` landmark, and the connect footer. There is no client router.

use dioxus::prelude::*;

mod components;
mod data;
mod views;

use components::{Footer, Navbar};
use data::{ALTERNATE_LANGUAGE, ALTERNATE_OG_LOCALE, ALTERNATE_URL, LANGUAGE, OG_LOCALE, SITE, UI};
use views::Home;

const FAVICON_SVG: Asset = asset!("/assets/favicon.svg");
const FAVICON_ICO: Asset = asset!("/assets/favicon.ico");
const MAIN_CSS: Asset = asset!("/assets/styling/main.css");
const TAILWIND_CSS: Asset = asset!("/assets/tailwind.css");
const THEME_COLOR: &str = "#11100e";

fn main() {
    dioxus::launch(App);
}

/// Root document: head metadata, skip link, navbar, home view, footer.
#[component]
fn App() -> Element {
    let og_title = format!("{} | {}", SITE.name, SITE.role);

    rsx! {
        document::Meta { charset: "utf-8" }
        document::Meta { name: "description", content: SITE.subheadline }
        document::Meta { name: "theme-color", content: THEME_COLOR }
        document::Meta { property: "og:title", content: og_title }
        document::Meta { property: "og:description", content: SITE.subheadline }
        document::Meta { property: "og:type", content: "website" }
        document::Meta { property: "og:url", content: SITE.website_url }
        document::Meta { property: "og:locale", content: OG_LOCALE }
        document::Meta { property: "og:locale:alternate", content: ALTERNATE_OG_LOCALE }

        document::Link { rel: "canonical", href: SITE.website_url }
        document::Link { rel: "alternate", hreflang: LANGUAGE, href: SITE.website_url }
        document::Link { rel: "alternate", hreflang: ALTERNATE_LANGUAGE, href: ALTERNATE_URL }

        document::Link { rel: "icon", r#type: "image/svg+xml", href: FAVICON_SVG }
        document::Link { rel: "alternate icon", r#type: "image/x-icon", href: FAVICON_ICO }
        document::Link { rel: "stylesheet", href: TAILWIND_CSS }
        document::Link { rel: "stylesheet", href: MAIN_CSS }

        a { class: "skip-link", href: "#content", "{UI.skip_to_content}" }
        Navbar {}
        main { id: "content", Home {} }
        Footer {}
    }
}
