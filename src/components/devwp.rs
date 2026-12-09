//! DevWP case study: real product screenshot, current architecture, links, and
//! a short note on the Tauri-to-Dioxus migration.

use dioxus::prelude::*;

use crate::components::{ActionLink, ActionVariant, Icon, IconName, SectionHeader};
use crate::data::{DEVWP, DEVWP_SECTION};

const DEVWP_SCREENSHOT: Asset = asset!("/assets/images/devwp-ui.webp");

/// DevWP case study with the current product screenshot and implementation
/// details.
#[component]
pub fn DevWpSpotlight() -> Element {
    rsx! {
        section {
            id: "devwp",
            class: "scroll-mt-24 border-t border-hairline py-20 sm:py-28",
            div { class: "mx-auto max-w-[1200px] px-6 sm:px-8 lg:px-12",
                SectionHeader {
                    title: DEVWP_SECTION.title.to_string(),
                    intro: DEVWP_SECTION.intro.to_string(),
                }

                figure { class: "mt-10",
                    img {
                        src: DEVWP_SCREENSHOT,
                        alt: DEVWP.screenshot_alt,
                        width: 1600,
                        height: 1072,
                        decoding: "async",
                        class: "w-full border border-hairline bg-panel",
                    }
                    figcaption { class: "mt-3 text-xs leading-relaxed text-dim",
                        "{DEVWP.screenshot_caption}"
                    }
                }

                div { class: "mt-12 grid gap-10 lg:grid-cols-[0.42fr_0.58fr] lg:gap-16",
                    div {
                        h3 { class: "font-display text-2xl text-ink", "What it is" }
                        p { class: "mt-3 text-base leading-relaxed text-muted", "{DEVWP.description}" }
                        div { class: "mt-6 flex flex-wrap items-center gap-x-6 gap-y-3",
                            ActionLink {
                                label: "Source".to_string(),
                                href: DEVWP.repo_url.to_string(),
                                variant: ActionVariant::Primary,
                                icon: Some(IconName::Github),
                            }
                            ActionLink {
                                label: "Releases".to_string(),
                                href: DEVWP.releases_url.to_string(),
                                variant: ActionVariant::Text,
                            }
                        }
                        p { class: "mt-4 text-sm text-dim", "{DEVWP.release_line}" }
                    }

                    div {
                        h3 { class: "font-display text-2xl text-ink", "What it handles" }
                        ul { class: "mt-4 space-y-3",
                            for item in DEVWP.capabilities {
                                li { key: "{item}", class: "flex items-start gap-3 text-sm leading-relaxed text-muted",
                                    Icon { name: IconName::Check, size: 16, class: "mt-0.5 text-rust" }
                                    span { "{item}" }
                                }
                            }
                        }
                    }
                }

                div { class: "mt-12 border-t border-hairline pt-8",
                    h3 { class: "font-display text-2xl text-ink", "A note on the migration" }
                    p { class: "mt-3 max-w-3xl text-base leading-relaxed text-muted", "{DEVWP.migration_note}" }
                }
            }
        }
    }
}
