//! Fixed navigation: wordmark, page links, GitHub link, mobile menu.

use dioxus::prelude::*;

use crate::data::Locale;
use crate::routes::Route;

use super::icons::{Icon, IconName};
use super::LanguageLink;

/// Fixed top navigation shared by the whole page.
#[component]
pub fn Navbar(
    alternate_url: String,
    alternate_label: String,
    alternate_language: String,
) -> Element {
    let locale = use_context::<Locale>();
    let site = locale.site;
    let ui = locale.ui;
    let mut menu_open = use_signal(|| false);
    let current_path = match use_route::<Route>() {
        Route::WorkIndex {} | Route::ProjectPage { .. } | Route::DevWpPage {} => "/work",
        Route::VenturesPage {} => "/ventures",
        Route::ToolboxPage {} | Route::NotePage { .. } | Route::TechnologyPage { .. } => "/notes",
        Route::AboutPage {} => "/about",
        Route::ContactPage {} => "/contact",
        _ => "",
    };
    let alternate_icon = if alternate_language.starts_with("sv") {
        IconName::FlagSweden
    } else {
        IconName::FlagAustralia
    };

    rsx! {
        header {
            class: "fixed inset-x-0 top-0 z-50 border-b border-hairline bg-void/95",
            onkeydown: move |event| {
                if menu_open() && event.key() == Key::Named(NamedKey::Escape) {
                    menu_open.set(false);
                }
            },
            nav {
                class: "mx-auto flex h-[72px] max-w-[1200px] items-center justify-between px-6 sm:px-8 lg:px-12",
                aria_label: ui.primary_nav,
                Link {
                    to: "/",
                    class: "flex items-baseline gap-3",
                    onclick: move |_| menu_open.set(false),
                    span { class: "font-display text-xl leading-none text-ink", "{site.name}" }
                    span { class: "hidden text-xs text-dim sm:inline", "{site.handle}" }
                }
                div { class: "hidden items-center gap-7 lg:flex",
                    for link in locale.nav_links {
                        Link {
                            key: "{link.href}",
                            to: link.href,
                            class: "nav-link text-sm text-muted transition-colors duration-150 hover:text-ink",
                            "data-active": if link.href == current_path { "true" } else { "false" },
                            aria_current: if link.href == current_path { "page" } else { "false" },
                            "{link.label}"
                        }
                    }
                }
                div { class: "flex items-center gap-4",
                    LanguageLink {
                        url: alternate_url,
                        label: alternate_label,
                        language: alternate_language,
                        icon: alternate_icon,
                    }
                    a {
                        href: "{site.github_url}",
                        target: "_blank",
                        rel: "noopener noreferrer",
                        class: "hidden items-center gap-1.5 text-sm text-muted transition-colors duration-150 hover:text-ink lg:inline-flex",
                        span { "{site.github_cta}" }
                        Icon { name: IconName::ArrowUpRight, size: 14 }
                    }
                    button {
                        r#type: "button",
                        class: "grid h-11 w-11 place-items-center text-ink lg:hidden",
                        aria_label: if menu_open() { ui.close_menu } else { ui.open_menu },
                        aria_expanded: if menu_open() { "true" } else { "false" },
                        aria_controls: "mobile-nav",
                        onclick: move |_| menu_open.set(!menu_open()),
                        Icon {
                            name: if menu_open() { IconName::Close } else { IconName::Menu },
                            size: 22
                        }
                    }
                }
            }
            if menu_open() {
                div {
                    id: "mobile-nav",
                    class: "menu-in border-t border-hairline bg-void px-6 pb-6 pt-2 lg:hidden",
                    nav { aria_label: ui.mobile_nav, class: "flex flex-col",
                        for link in locale.nav_links {
                            Link {
                                key: "{link.href}",
                                to: link.href,
                                class: if link.href == current_path {
                                    "border-b border-hairline/70 py-3 text-sm text-ink transition-colors duration-150 hover:text-ink"
                                } else {
                                    "border-b border-hairline/70 py-3 text-sm text-muted transition-colors duration-150 hover:text-ink"
                                },
                                "data-active": if link.href == current_path { "true" } else { "false" },
                                aria_current: if link.href == current_path { "page" } else { "false" },
                                onclick: move |_| menu_open.set(false),
                                "{link.label}"
                            }
                        }
                    }
                    a {
                        href: "{site.github_url}",
                        target: "_blank",
                        rel: "noopener noreferrer",
                        class: "mt-5 inline-flex items-center gap-2 text-sm text-muted transition-colors duration-150 hover:text-ink",
                        "{site.github_cta}"
                        Icon { name: IconName::ArrowUpRight, size: 14 }
                    }
                }
            }
        }
    }
}
