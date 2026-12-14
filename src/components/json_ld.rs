//! JSON-LD block rendered into the page body.
//!
//! Structured data is kept in the view DOM rather than the document head so it
//! follows the route component and cannot accumulate across client-side
//! navigation. Search engines accept JSON-LD anywhere in the document.

use dioxus::prelude::*;

#[component]
pub fn JsonLd(json: String) -> Element {
    let json = json.replace('<', "\\u003c");
    rsx! {
        script {
            r#type: "application/ld+json",
            dangerous_inner_html: json,
        }
    }
}
