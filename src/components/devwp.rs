//! DevWP case study: real product screenshot, current architecture, links, and
//! a short note on the Tauri-to-Dioxus migration.

use dioxus::prelude::*;

use crate::components::{ActionLink, ActionVariant, Icon, IconName, RelatedNotes, SectionHeader};
use crate::data::Locale;

const DEVWP_SCREENSHOTS: [Asset; 2] = [
    asset!("/assets/images/devwp-sites.webp"),
    asset!("/assets/images/devwp-site-detail.webp"),
];

/// DevWP case study with the current product screenshots and implementation
/// details.
#[component]
pub fn DevWpSpotlight() -> Element {
    let locale = use_context::<Locale>();
    let devwp = locale.devwp;
    let ui = locale.ui;
    let mut slide = use_signal(|| 0usize);
    let count = devwp.screenshots.len();
    let active = slide();
    let screenshot = devwp.screenshots[active];
    let previous = (active + count - 1) % count;
    let next = (active + 1) % count;

    rsx! {
        section {
            id: "devwp",
            class: "scroll-mt-24 border-t border-hairline py-20 sm:py-28",
            div { class: "mx-auto max-w-[1200px] px-6 sm:px-8 lg:px-12",
                SectionHeader {
                    title: locale.devwp_section.title.to_string(),
                    intro: locale.devwp_section.intro.to_string(),
                }

                figure {
                    class: "mt-10",
                    role: "group",
                    aria_roledescription: "carousel",
                    aria_label: ui.devwp_screenshots,
                    img {
                        key: "{active}",
                        src: DEVWP_SCREENSHOTS[active],
                        alt: screenshot.alt,
                        width: 1200,
                        height: 800,
                        decoding: "async",
                        class: "media-swap w-full border border-hairline bg-panel",
                    }
                    div { class: "mt-4 flex flex-col gap-4 sm:flex-row sm:items-start sm:justify-between",
                        figcaption {
                            class: "max-w-xl text-xs leading-relaxed text-dim",
                            aria_live: "polite",
                            "{screenshot.caption}"
                        }
                        div { class: "flex shrink-0 items-center gap-2",
                            button {
                                r#type: "button",
                                class: "grid h-10 w-10 place-items-center border border-hairline text-muted transition duration-150 hover:border-rust hover:text-ink active:translate-y-px",
                                aria_label: ui.previous_screenshot,
                                onclick: move |_| slide.set(previous),
                                Icon { name: IconName::ArrowLeft, size: 18 }
                            }
                            span {
                                class: "min-w-12 text-center text-xs text-dim",
                                aria_hidden: "true",
                                "{active + 1} / {count}"
                            }
                            button {
                                r#type: "button",
                                class: "grid h-10 w-10 place-items-center border border-hairline text-muted transition duration-150 hover:border-rust hover:text-ink active:translate-y-px",
                                aria_label: ui.next_screenshot,
                                onclick: move |_| slide.set(next),
                                Icon { name: IconName::ArrowRight, size: 18 }
                            }
                        }
                    }
                }

                div { class: "mt-12 grid gap-10 lg:grid-cols-[0.42fr_0.58fr] lg:gap-16",
                    div {
                        h3 { class: "font-display text-2xl text-ink", "{ui.what_it_is}" }
                        p { class: "mt-3 text-base leading-relaxed text-muted", "{devwp.description}" }
                        div { class: "mt-6 flex flex-wrap items-center gap-x-6 gap-y-3",
                            ActionLink {
                                label: ui.source.to_string(),
                                href: devwp.repo_url.to_string(),
                                variant: ActionVariant::Primary,
                                icon: Some(IconName::Github),
                            }
                            ActionLink {
                                label: ui.releases.to_string(),
                                href: devwp.releases_url.to_string(),
                                variant: ActionVariant::Text,
                            }
                        }
                        p { class: "mt-4 text-sm text-dim", "{devwp.release_line}" }
                    }

                    div {
                        h3 { class: "font-display text-2xl text-ink", "{ui.what_it_handles}" }
                        ul { class: "mt-4 space-y-3",
                            for item in devwp.capabilities {
                                li { key: "{item}", class: "flex items-start gap-3 text-sm leading-relaxed text-muted",
                                    Icon { name: IconName::Check, size: 16, class: "mt-0.5 text-rust" }
                                    span { "{item}" }
                                }
                            }
                        }
                    }
                }

                div { class: "mt-12 border-t border-hairline pt-8",
                    h3 { class: "font-display text-2xl text-ink", "{ui.migration_heading}" }
                    p { class: "mt-3 max-w-3xl text-base leading-relaxed text-muted", "{devwp.migration_note}" }
                }

                RelatedNotes {
                    ids: vec![
                        "devwp-migration".to_string(),
                        "devwp-shared-stack".to_string(),
                    ],
                }
            }
        }
    }
}
