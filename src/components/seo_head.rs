//! Managed head writer for per-page SEO tags.
//!
//! Dioxus 0.8 alpha head components append to the document and deduplicate by
//! `href|rel`, so two hreflang links that share a URL (the self link and
//! `x-default`) collide. They also accumulate across client-side navigation.
//! This component replaces every tag it owns on mount, which keeps canonical,
//! hreflang, Open Graph, and Twitter tags to exactly one set per page.

use dioxus::prelude::*;

#[component]
pub fn SeoHead(json: String) -> Element {
    use_effect(move || {
        let json = json.replace('<', "\\u003c");
        let script = format!(
            r#"
            (() => {{
                document.querySelectorAll('[data-seo]').forEach((element) => element.remove());
                for (const tag of {json}) {{
                    const element = document.createElement(tag.tag);
                    for (const [key, value] of Object.entries(tag)) {{
                        if (key !== 'tag') element.setAttribute(key, value);
                    }}
                    element.setAttribute('data-seo', '');
                    document.head.appendChild(element);
                }}
            }})();
            "#
        );
        let _ = document::eval(&script);
    });

    VNode::empty()
}
