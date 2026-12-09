//! Hero: first-person introduction, portrait, and a short "Now" list.

use dioxus::prelude::*;

use crate::data::{HERO_CTAS, NOW_ITEMS, SITE};

use super::icons::{Icon, IconName};
use super::primitives::{ActionLink, ActionVariant};

const AVATAR: Asset = asset!("/assets/images/spizeak-avatar.webp");

/// Landing hero. Owns the single `h1` on the page.
#[component]
pub fn Hero() -> Element {
    rsx! {
        section { id: "top", class: "pb-20 pt-28 sm:pb-28 sm:pt-36",
            div { class: "mx-auto max-w-[1200px] px-6 sm:px-8 lg:px-12",
                div { class: "grid gap-14 lg:grid-cols-[minmax(0,1.35fr)_minmax(17rem,0.65fr)] lg:gap-20",
                    div {
                        p { class: "text-sm text-muted", "{SITE.role}" }
                        h1 { class: "mt-5 max-w-3xl font-display text-5xl font-normal leading-[0.98] tracking-tight text-balance text-ink sm:text-6xl lg:text-7xl",
                            "{SITE.headline}"
                        }
                        p { class: "mt-7 max-w-xl text-base leading-relaxed text-muted sm:text-lg",
                            "{SITE.subheadline}"
                        }
                        div { class: "mt-8 flex flex-wrap items-center gap-x-6 gap-y-3",
                            for (index, cta) in HERO_CTAS.iter().enumerate() {
                                ActionLink {
                                    key: "{cta.href}",
                                    label: cta.label.to_string(),
                                    href: cta.href.to_string(),
                                    variant: if index == 0 { ActionVariant::Primary } else { ActionVariant::Text },
                                }
                            }
                        }
                    }

                    aside { class: "lg:pt-1",
                        figure {
                            img {
                                src: AVATAR,
                                alt: SITE.name,
                                width: 320,
                                height: 320,
                                class: "h-28 w-28 rounded-full object-cover sm:h-32 sm:w-32",
                            }
                            figcaption { class: "mt-4 max-w-xs text-sm leading-relaxed text-muted",
                                "Most days: Rust, Docker, and a terminal."
                            }
                        }

                        div { class: "mt-10 border-t border-hairline pt-6",
                            h2 { class: "font-display text-2xl text-ink", "Now" }
                            ul {
                                for item in NOW_ITEMS {
                                    li { key: "{item.href}", class: "border-b border-hairline/70 last:border-0",
                                        a {
                                            href: "{item.href}",
                                            target: "_blank",
                                            rel: "noopener noreferrer",
                                            class: "group flex items-baseline justify-between gap-4 py-3",
                                            span { class: "min-w-0",
                                                span { class: "block text-xs text-dim", "{item.label}" }
                                                span { class: "mt-0.5 block text-sm text-ink transition-colors duration-150 group-hover:text-rust",
                                                    "{item.value}"
                                                }
                                            }
                                            Icon {
                                                name: if item.href.starts_with('#') {
                                                    IconName::ArrowRight
                                                } else {
                                                    IconName::ArrowUpRight
                                                },
                                                size: 14,
                                                class: "text-dim transition-colors duration-150 group-hover:text-rust",
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
