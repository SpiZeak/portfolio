//! Hero: first-person introduction, portrait, and current shipping status.

use dioxus::prelude::*;

use crate::data::{Lang, Locale};

use super::icons::{Icon, IconName};
use super::primitives::{ActionLink, ActionVariant};

const AVATAR: Asset = asset!("/assets/images/spizeak-avatar.avif");
const AVATAR_640: Asset = asset!("/assets/images/spizeak-avatar-640.avif");
const AVATAR_320: Asset = asset!("/assets/images/spizeak-avatar-320.avif");

/// Landing hero. Owns the single `h1` on the page.
#[component]
pub fn Hero() -> Element {
    let locale = use_context::<Locale>();
    let site = locale.site;
    let devwp = locale.devwp;
    let ui = locale.ui;
    let avatar_srcset = format!("{AVATAR_320} 320w, {AVATAR_640} 640w, {AVATAR} 1280w");
    let heading_leading = match locale.lang {
        Lang::En => "leading-[0.98]",
        Lang::Sv => "leading-[1.1]",
    };
    // Instrument Serif lets the f's hook collide with the dots of a following
    // ö at display sizes; give the umlaut a hair of extra space.
    let headline = if let Some((before, after)) = site.headline.split_once('ö') {
        rsx! {
            "{before}"
            span { class: "umlaut-gap", "ö" }
            "{after}"
        }
    } else {
        rsx! { "{site.headline}" }
    };
    rsx! {
        section { id: "top", class: "pb-20 pt-28 sm:pb-28 sm:pt-36",
            div { class: "mx-auto max-w-[1200px] px-6 sm:px-8 lg:px-12",
                div { class: "grid gap-14 lg:grid-cols-[minmax(0,1.35fr)_minmax(17rem,0.65fr)] lg:gap-20",
                    div {
                        p { class: "rise-in text-sm text-muted", "{site.role}" }
                        h1 { class: "rise-in rise-in-delay-1 mt-5 max-w-3xl font-display text-5xl font-normal {heading_leading} tracking-tight text-balance text-ink sm:text-6xl lg:text-7xl",
                            {headline}
                        }
                        p { class: "rise-in rise-in-delay-2 mt-7 max-w-xl text-base leading-relaxed text-muted sm:text-lg",
                            "{site.subheadline}"
                        }
                        div { class: "rise-in rise-in-delay-3 mt-8 flex flex-wrap items-center gap-x-6 gap-y-3",
                            for (index, cta) in locale.hero_ctas.iter().enumerate() {
                                ActionLink {
                                    key: "{cta.href}",
                                    label: cta.label.to_string(),
                                    href: cta.href.to_string(),
                                    variant: if index == 0 { ActionVariant::Primary } else { ActionVariant::Text },
                                }
                            }
                        }
                    }

                    aside { class: "rise-in rise-in-delay-2 lg:pt-1",
                        div { class: "grid gap-3 sm:grid-cols-[20rem_minmax(0,1fr)] sm:items-start sm:gap-8 lg:block lg:max-w-[20rem]",
                            figure { class: "max-w-[20rem]",
                                img {
                                    src: AVATAR,
                                    srcset: "{avatar_srcset}",
                                    sizes: "320px",
                                    alt: site.name,
                                    width: 320,
                                    height: 320,
                                    fetchpriority: "high",
                                    decoding: "async",
                                    class: "aspect-square w-full border border-hairline object-cover grayscale-[40%] transition-[filter] duration-500 hover:grayscale-0",
                                }
                                figcaption { class: "mt-4 flex items-baseline justify-between gap-4 border-t border-hairline pt-3",
                                    span { class: "text-sm text-ink", "{site.name}" }
                                    span { class: "text-xs text-dim", "{site.handle}" }
                                }
                            }

                            div { class: "sm:flex sm:h-80 sm:flex-col sm:justify-center sm:gap-6 lg:block lg:h-auto",
                                p { class: "text-sm leading-relaxed text-muted lg:mt-3",
                                    "{ui.daily_summary}"
                                }

                                a {
                                    href: devwp.releases_url,
                                    target: "_blank",
                                    rel: "noopener noreferrer",
                                    class: "group mt-3 flex items-center justify-between gap-4 border-t border-hairline pt-4 sm:mt-0 lg:mt-6",
                                    span { class: "flex items-center gap-2.5",
                                        span { class: "status-pulse h-1.5 w-1.5 shrink-0 rounded-full bg-rust" }
                                        span {
                                            span { class: "block text-sm text-muted transition-colors duration-150 group-hover:text-ink",
                                                "{ui.shipping_devwp}"
                                            }
                                            span { class: "mt-1 block text-xs text-dim", "{devwp.release_line}" }
                                        }
                                    }
                                    Icon {
                                        name: IconName::ArrowUpRight,
                                        size: 15,
                                        class: "shrink-0 text-dim transition duration-150 group-hover:-translate-y-0.5 group-hover:translate-x-0.5 group-hover:text-rust",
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
