//! Shared UI primitives: section headings and action links.

use dioxus::prelude::*;

use super::breadcrumbs::{Breadcrumbs, Crumb};
use super::icons::{Icon, IconName};

/// Plain section heading with a short intro.
#[component]
pub fn SectionHeader(
    title: String,
    intro: String,
    #[props(default)] id: Option<String>,
) -> Element {
    rsx! {
        header { class: "max-w-2xl",
            h2 {
                id: id,
                class: "font-display text-4xl font-normal leading-[1.05] tracking-tight text-balance text-ink sm:text-5xl",
                "{title}"
            }
            p { class: "mt-5 max-w-xl text-base leading-relaxed text-muted", "{intro}" }
        }
    }
}

/// Page-level heading for standalone routes. The home page uses `Hero` for
/// its `h1`, while every other page uses this component.
#[component]
pub fn PageHeader(
    title: String,
    #[props(default)] intro: String,
    #[props(default)] id: Option<String>,
    #[props(default)] breadcrumbs: Vec<Crumb>,
    #[props(default)] logo: Option<Asset>,
) -> Element {
    let has_breadcrumbs = !breadcrumbs.is_empty();
    rsx! {
        header { class: "max-w-2xl",
            if has_breadcrumbs {
                Breadcrumbs { items: breadcrumbs }
            }
            if let Some(logo) = logo {
                div { class: "mt-8 flex items-center gap-4",
                    div { class: "flex h-14 w-14 shrink-0 items-center justify-center overflow-hidden",
                        img {
                            src: logo,
                            alt: "",
                            aria_hidden: "true",
                            width: 56,
                            height: 56,
                            decoding: "async",
                            class: "h-full w-full object-contain",
                        }
                    }
                    h1 {
                        id: id,
                        class: "min-w-0 font-display text-5xl font-normal leading-[1.02] tracking-tight text-balance text-ink sm:text-6xl",
                        "{title}"
                    }
                }
            } else {
                h1 {
                    id: id,
                    class: "mt-5 font-display text-5xl font-normal leading-[1.02] tracking-tight text-balance text-ink sm:text-6xl",
                    "{title}"
                }
            }
            if !intro.is_empty() {
                p { class: "mt-5 max-w-xl text-base leading-relaxed text-muted", "{intro}" }
            }
        }
    }
}

/// Visual weight for an action link.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum ActionVariant {
    Primary,
    #[default]
    Text,
}

/// Link styled as a primary action or an underlined text link. External links
/// open in a new tab safely; internal hash links stay in the document.
#[component]
pub fn ActionLink(
    label: String,
    href: String,
    #[props(default)] variant: ActionVariant,
    #[props(default)] icon: Option<IconName>,
    #[props(default)] class: String,
    #[props(default)] new_tab_note: String,
) -> Element {
    let external = href.starts_with("http://") || href.starts_with("https://");
    let variant_class = match variant {
        ActionVariant::Primary => {
            "bg-rust px-5 py-3 text-void hover:bg-amber active:translate-y-px"
        }
        ActionVariant::Text => {
            "text-ink underline decoration-hairline underline-offset-4 hover:decoration-rust"
        }
    };
    let trailing = icon.unwrap_or(if external {
        IconName::ArrowUpRight
    } else {
        IconName::ArrowRight
    });
    let link_class = format!(
        "group inline-flex items-center gap-2 text-sm font-medium transition duration-150 {variant_class} {class}"
    );

    if href.starts_with('/') {
        rsx! {
            Link {
                to: href,
                class: "{link_class}",
                span { "{label}" }
                Icon {
                    name: trailing,
                    size: 15,
                    class: "transition-transform duration-150 group-hover:translate-x-0.5",
                }
            }
        }
    } else {
        rsx! {
            a {
                href: "{href}",
                class: "{link_class}",
                target: external.then_some("_blank"),
                rel: external.then_some("noopener noreferrer"),
                span { "{label}" }
                if external && !new_tab_note.is_empty() {
                    span { class: "sr-only", " ({new_tab_note})" }
                }
                Icon {
                    name: trailing,
                    size: 15,
                    class: "transition-transform duration-150 group-hover:translate-x-0.5",
                }
            }
        }
    }
}
