//! Breadcrumb trail for standalone pages.

use dioxus::prelude::*;

use crate::data::Locale;

/// One breadcrumb. Items without a link are the current page.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Crumb {
    pub label: String,
    pub href: Option<String>,
}

impl Crumb {
    /// A breadcrumb that links to an ancestor page.
    pub fn link(label: impl Into<String>, href: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            href: Some(href.into()),
        }
    }

    /// The current page, rendered as plain text.
    pub fn current(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            href: None,
        }
    }
}

/// Ordered breadcrumb trail. The last item should be the current page.
#[component]
pub fn Breadcrumbs(items: Vec<Crumb>) -> Element {
    let locale = use_context::<Locale>();
    let ui = locale.ui;

    rsx! {
        nav { aria_label: ui.breadcrumb, class: "text-sm text-muted",
            ol { class: "flex flex-wrap items-center gap-x-2 gap-y-1",
                for (index, item) in items.iter().enumerate() {
                    li { key: "{index}-{item.label}", class: "flex items-center gap-x-2",
                        if index > 0 {
                            span { aria_hidden: "true", class: "text-dim", "/" }
                        }
                        if let Some(href) = item.href.as_ref() {
                            Link {
                                to: href.clone(),
                                class: "transition-colors duration-150 hover:text-ink",
                                "{item.label}"
                            }
                        } else {
                            span { aria_current: "page", class: "text-ink", "{item.label}" }
                        }
                    }
                }
            }
        }
    }
}
