//! Per-page document metadata: title, description, canonical, hreflang, Open
//! Graph, Twitter cards, and JSON-LD. The path determines the canonical and
//! alternate URLs.

use dioxus::prelude::*;
use serde_json::json;

use crate::data::{Lang, Locale};
use crate::seo;
use crate::site_urls;

use super::{JsonLd, SeoHead};

#[component]
pub fn PageMeta(
    title: String,
    description: String,
    path: String,
    #[props(default)] image: Option<String>,
    #[props(default)] image_alt: Option<String>,
    #[props(default)] image_width: Option<u32>,
    #[props(default)] image_height: Option<u32>,
    #[props(default)] og_type: Option<String>,
    #[props(default)] noindex: bool,
    #[props(default)] extra_json_ld: Option<String>,
) -> Element {
    let locale = use_context::<Locale>();
    let urls = site_urls::resolve_for_lang(&path, locale.lang);

    let description = seo::describe(&description);
    let page_label = title
        .split(" | ")
        .next()
        .unwrap_or(title.as_str())
        .trim()
        .to_string();
    let og_title = title.clone();
    let og_description = description.clone();

    let custom_image = image.is_some();
    let image_path = image.unwrap_or_else(|| seo::DEFAULT_OG_IMAGE.to_string());
    let og_image = format!("{}{}", urls.origin, image_path);
    let image_type = seo::image_mime(&image_path);
    let og_image_alt = image_alt.unwrap_or_else(|| {
        if page_label == locale.site.name {
            format!("{} | {}", locale.site.name, locale.site.role)
        } else {
            format!("{} | {}", page_label, locale.site.name)
        }
    });
    let (image_width, image_height) = if custom_image {
        (image_width.unwrap_or(0), image_height.unwrap_or(0))
    } else {
        (seo::OG_IMAGE_WIDTH, seo::OG_IMAGE_HEIGHT)
    };
    let has_image_dimensions = image_width > 0 && image_height > 0;
    let og_type = og_type.unwrap_or_else(|| "website".to_string());

    let canonical = urls.canonical.clone();
    let alternate = urls.alternate.clone();
    let language = urls.language;
    let alternate_language = urls.alternate_language;
    let x_default = match locale.lang {
        Lang::En => urls.canonical.clone(),
        Lang::Sv => urls.alternate.clone(),
    };

    let breadcrumbs = if noindex {
        None
    } else {
        seo::breadcrumbs_json(&locale, &path, &page_label, &urls.origin)
    };

    let mut tags = vec![
        json!({"tag": "meta", "name": "description", "content": description}),
        json!({"tag": "meta", "property": "og:title", "content": og_title}),
        json!({"tag": "meta", "property": "og:description", "content": og_description}),
        json!({"tag": "meta", "property": "og:type", "content": og_type}),
        json!({"tag": "meta", "property": "og:url", "content": urls.canonical}),
        json!({"tag": "meta", "property": "og:image", "content": og_image}),
        json!({"tag": "meta", "property": "og:image:type", "content": image_type}),
        json!({"tag": "meta", "property": "og:image:alt", "content": og_image_alt}),
        json!({"tag": "meta", "name": "twitter:card", "content": "summary_large_image"}),
        json!({"tag": "meta", "name": "twitter:title", "content": title}),
        json!({"tag": "meta", "name": "twitter:description", "content": description}),
        json!({"tag": "meta", "name": "twitter:image", "content": og_image}),
        json!({"tag": "meta", "name": "twitter:image:alt", "content": og_image_alt}),
        json!({"tag": "meta", "name": "author", "content": locale.site.name}),
    ];
    if has_image_dimensions {
        tags.push(json!({"tag": "meta", "property": "og:image:width", "content": image_width.to_string()}));
        tags.push(json!({"tag": "meta", "property": "og:image:height", "content": image_height.to_string()}));
    }
    if noindex {
        tags.push(json!({"tag": "meta", "name": "robots", "content": "noindex"}));
    } else {
        tags.push(json!({"tag": "meta", "name": "robots", "content": "index,follow,max-image-preview:large"}));
        tags.push(json!({"tag": "link", "rel": "canonical", "href": canonical}));
        tags.push(json!({"tag": "link", "rel": "alternate", "hreflang": language, "href": urls.canonical}));
        tags.push(json!({"tag": "link", "rel": "alternate", "hreflang": alternate_language, "href": alternate}));
        tags.push(
            json!({"tag": "link", "rel": "alternate", "hreflang": "x-default", "href": x_default}),
        );
    }

    let head = serde_json::Value::Array(tags).to_string();

    rsx! {
        document::Title { "{title}" }
        SeoHead { json: head }

        if let Some(json) = breadcrumbs {
            JsonLd { json }
        }
        if let Some(json) = extra_json_ld {
            JsonLd { json }
        }
    }
}
