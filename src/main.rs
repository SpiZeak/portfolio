//! Multi-page founder hub for Max Trewhitt (SpiZeak).
//!
//! Every section has its own route. The home page links into the work index,
//! project pages, DevWP under work, ventures, the toolbox, technology pages,
//! about, and contact, each with its own metadata.

use dioxus::prelude::*;

mod components;
mod data;
mod data_sv;
mod languages;
mod logos;
mod routes;
mod screenshots;
mod seo;
mod site_urls;
mod views;

use components::{JsonLd, MatrixEasterEgg};
use data::{Lang, EN};
use data_sv::SV;
use routes::Route;

const FAVICON_SVG: Asset = asset!("/assets/favicon.svg");
const FAVICON_ICO: Asset = asset!("/assets/favicon.ico");
const MAIN_CSS: Asset = asset!("/assets/styling/main.css");
const TAILWIND_CSS: Asset = asset!("/assets/tailwind.css");

fn main() {
    // Prerendered documents arrive with the rendered tree already inside
    // #main. Dioxus appends its own tree on mount, so clear the snapshot
    // first; otherwise the page renders twice in the DOM.
    #[cfg(target_arch = "wasm32")]
    if let Some(root) = web_sys::window()
        .and_then(|window| window.document())
        .and_then(|document| document.get_element_by_id("main"))
    {
        root.set_inner_html("");
    }

    dioxus::launch(App);
}

/// Root document: common head tags, skip link, and the router. Page-specific
/// metadata lives in each view so titles and canonicals follow the route.
#[component]
fn App() -> Element {
    let site_urls::SiteUrls {
        lang,
        language,
        og_locale,
        alternate_og_locale,
        ..
    } = site_urls::resolve();
    let locale = match lang {
        Lang::En => EN,
        Lang::Sv => SV,
    };
    use_context_provider(|| locale);

    let site = locale.site;
    let ui = locale.ui;
    let json_ld = seo::site_graph(&locale, site.website_url);

    use_effect(move || {
        let _ = document::eval(&format!("document.documentElement.lang = '{language}'"));
        site_urls::persist_local_language(locale.lang);
        // The arrival curtain in `index.html` covers the page until the first
        // frame is ready, then lifts. Two frames let the app paint behind it.
        let _ = document::eval(
            "requestAnimationFrame(() => requestAnimationFrame(() => \
             document.documentElement.classList.remove('lang-handoff')));",
        );
    });

    rsx! {
        document::Meta { property: "og:site_name", content: site.name }
        document::Meta { property: "og:locale", content: og_locale }
        document::Meta { property: "og:locale:alternate", content: alternate_og_locale }

        document::Link { rel: "icon", r#type: "image/svg+xml", href: FAVICON_SVG }
        document::Link { rel: "icon", r#type: "image/x-icon", href: FAVICON_ICO }
        document::Link { rel: "stylesheet", href: TAILWIND_CSS }
        document::Link { rel: "stylesheet", href: MAIN_CSS }

        a { class: "skip-link", href: "#content", "{ui.skip_to_content}" }
        MatrixEasterEgg {}
        div { class: "site-shell",
            Router::<Route> {}
        }
        JsonLd { json: json_ld }
    }
}
