//! Per-page document metadata: title, description, canonical, hreflang, and
//! Open Graph tags. The path determines the canonical and alternate URLs.

use dioxus::prelude::*;

use crate::data::Locale;
use crate::site_urls;

#[component]
pub fn PageMeta(
    title: String,
    description: String,
    path: String,
    #[props(default)] image: Option<String>,
) -> Element {
    let locale = use_context::<Locale>();
    let urls = site_urls::resolve_for_lang(&path, locale.lang);
    let og_title = title.clone();
    let og_description = description.clone();
    let canonical = urls.canonical.clone();
    let og_image = image.map(|image| format!("{}{}", urls.origin, image));

    rsx! {
        document::Title { "{title}" }
        document::Meta { name: "description", content: description }
        document::Meta { property: "og:title", content: og_title }
        document::Meta { property: "og:description", content: og_description }
        document::Meta { property: "og:url", content: urls.canonical.clone() }
        if let Some(image) = og_image {
            document::Meta { property: "og:image", content: image }
        }
        document::Link { rel: "canonical", href: canonical }
        document::Link { rel: "alternate", hreflang: urls.language, href: urls.canonical }
        document::Link { rel: "alternate", hreflang: urls.alternate_language, href: urls.alternate }
        document::Meta { name: "author", content: locale.site.name }
    }
}
