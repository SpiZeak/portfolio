//! Open-source template band: the Zola and Tailwind boilerplate behind every
//! Zola site in the portfolio, with a quick start and links to the live builds.

use dioxus::prelude::*;

use super::icons::{Icon, IconName};
use super::primitives::{ActionLink, ActionVariant};
use crate::data::Locale;

/// Bordered marketing band for the zola-tailwind boilerplate.
#[component]
pub fn TemplateSection() -> Element {
    let locale = use_context::<Locale>();
    let template = locale.template;

    rsx! {
        section {
            id: "{template.id}",
            class: "scroll-mt-24 border-t border-hairline py-20 sm:py-28",
            div { class: "mx-auto max-w-[1200px] px-6 sm:px-8 lg:px-12",
                div { class: "border border-hairline bg-panel p-6 sm:p-10 lg:p-12",
                    div { class: "grid gap-10 lg:grid-cols-[0.52fr_0.48fr] lg:items-center lg:gap-16",
                        div { class: "min-w-0",
                            p { class: "text-xs uppercase tracking-[0.18em] text-rust", "{template.eyebrow}" }
                            h2 { class: "mt-4 max-w-xl font-display text-3xl font-normal leading-[1.08] tracking-tight text-balance text-ink sm:text-4xl",
                                "{template.title}"
                            }
                            p { class: "mt-5 max-w-xl text-base leading-relaxed text-muted",
                                "{template.description}"
                            }
                            div { class: "mt-7",
                                ActionLink {
                                    label: template.repo_cta.to_string(),
                                    href: template.repo_url.to_string(),
                                    variant: ActionVariant::Primary,
                                    icon: Some(IconName::Github),
                                }
                            }
                            p { class: "mt-4 text-xs leading-relaxed text-dim", "{template.meta}" }
                        }

                        div { class: "min-w-0 border border-hairline bg-void/60",
                            div { class: "flex items-center gap-3 border-b border-hairline px-4 py-3",
                                div { class: "flex items-center gap-1.5", aria_hidden: "true",
                                    span { class: "h-2 w-2 rounded-full bg-hairline" }
                                    span { class: "h-2 w-2 rounded-full bg-hairline" }
                                    span { class: "h-2 w-2 rounded-full bg-rust" }
                                }
                                span { class: "ml-auto font-mono text-[0.7rem] text-dim", "{template.name}" }
                            }
                            pre { class: "overflow-x-auto whitespace-pre-wrap break-words p-4 font-mono text-xs leading-[1.9] text-muted sm:p-5",
                                code {
                                    for command in template.quick_start {
                                        span { key: "{command}", class: "block",
                                            span { class: "text-rust", "$ " }
                                            "{command}"
                                        }
                                    }
                                }
                            }
                            div { class: "border-t border-hairline px-4 py-3 font-mono text-[0.7rem] text-dim",
                                "{template.terminal_note}"
                            }
                        }
                    }

                    div { class: "mt-10 flex flex-col gap-3 border-t border-hairline pt-5 sm:flex-row sm:items-baseline sm:justify-between sm:gap-8",
                        p { class: "text-xs text-dim", "{template.built_with_label}" }
                        div { class: "flex flex-wrap items-center gap-x-6 gap-y-2",
                            for link in template.built_with {
                                a {
                                    key: "{link.href}",
                                    href: "{link.href}",
                                    target: "_blank",
                                    rel: "noopener noreferrer",
                                    class: "group inline-flex items-center gap-1.5 text-sm text-ink transition-colors duration-150 hover:text-rust",
                                    span { "{link.label}" }
                                    Icon {
                                        name: IconName::ArrowUpRight,
                                        size: 13,
                                        class: "text-dim transition duration-150 group-hover:-translate-y-0.5 group-hover:translate-x-0.5 group-hover:text-rust",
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
