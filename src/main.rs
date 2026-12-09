//! Single-page founder hub for Max Trewhitt (SpiZeak).
//!
//! The app is a hash-anchored document: a fixed navbar, the home view in a
//! `main` landmark, and the connect footer. There is no client router.

use dioxus::prelude::*;

mod components;
mod data;
mod data_sv;
mod site_urls;
mod views;

use components::{Footer, Navbar};
use data::{Lang, EN};
use data_sv::SV;
use site_urls::SiteUrls;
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
    let SiteUrls {
        canonical,
        alternate,
        lang,
        language,
        og_locale,
        alternate_language,
        alternate_og_locale,
        alternate_label,
    } = site_urls::resolve();
    let locale = match lang {
        Lang::En => EN,
        Lang::Sv => SV,
    };
    use_context_provider(|| locale);

    let site = locale.site;
    let ui = locale.ui;
    let og_title = format!("{} | {}", site.name, site.role);

    use_effect(move || {
        let _ = document::eval(&format!("document.documentElement.lang = '{language}'"));
    });

    rsx! {
        document::Title { "{og_title}" }
        document::Meta { charset: "utf-8" }
        document::Meta { name: "description", content: site.subheadline }
        document::Meta { name: "theme-color", content: THEME_COLOR }
        document::Meta { property: "og:title", content: og_title }
        document::Meta { property: "og:description", content: site.subheadline }
        document::Meta { property: "og:type", content: "website" }
        document::Meta { property: "og:url", content: canonical.clone() }
        document::Meta { property: "og:locale", content: og_locale }
        document::Meta { property: "og:locale:alternate", content: alternate_og_locale }

        document::Link { rel: "canonical", href: canonical.clone() }
        document::Link { rel: "alternate", hreflang: language, href: canonical }
        document::Link { rel: "alternate", hreflang: alternate_language, href: alternate.clone() }

        document::Link { rel: "icon", r#type: "image/svg+xml", href: FAVICON_SVG }
        document::Link { rel: "alternate icon", r#type: "image/x-icon", href: FAVICON_ICO }
        document::Link { rel: "stylesheet", href: TAILWIND_CSS }
        document::Link { rel: "stylesheet", href: MAIN_CSS }

        a { class: "skip-link", href: "#content", "{ui.skip_to_content}" }
        Navbar {
            alternate_url: alternate,
            alternate_label: alternate_label.to_string(),
            alternate_language: alternate_language.to_string(),
        }
        main { id: "content", Home {} }
        Footer {}
    }
}
