//! Not found page for unknown routes and unknown project slugs.

use dioxus::prelude::*;

use crate::components::{ActionLink, ActionVariant, Breadcrumbs, Crumb, PageMeta};
use crate::data::Locale;

#[component]
pub fn NotFound(segments: Vec<String>) -> Element {
    let locale = use_context::<Locale>();
    let site = locale.site;
    let ui = locale.ui;
    let path = if segments.is_empty() {
        "/".to_string()
    } else {
        format!("/{}", segments.join("/"))
    };

    rsx! {
        PageMeta {
            title: format!("{} | {}", ui.not_found_title, site.name),
            description: ui.not_found_body.to_string(),
            path,
        }
        document::Meta { name: "robots", content: "noindex" }
        section { class: "page-in flex min-h-[70vh] items-center pb-20 pt-28 sm:pb-28 sm:pt-36",
            div { class: "mx-auto w-full max-w-[1200px] px-6 sm:px-8 lg:px-12",
                Breadcrumbs {
                    items: vec![
                        Crumb::link(ui.home, "/"),
                        Crumb::current(ui.not_found_title),
                    ],
                }
                p { class: "mt-8 text-xs text-dim", "404" }
                h1 { class: "mt-3 max-w-2xl font-display text-5xl font-normal leading-[1.05] tracking-tight text-balance text-ink sm:text-6xl",
                    "{ui.not_found_title}"
                }
                p { class: "mt-5 max-w-xl text-base leading-relaxed text-muted",
                    "{ui.not_found_body}"
                }
                div { class: "mt-8",
                    ActionLink {
                        label: ui.home.to_string(),
                        href: "/".to_string(),
                        variant: ActionVariant::Primary,
                    }
                }
            }
        }
    }
}
