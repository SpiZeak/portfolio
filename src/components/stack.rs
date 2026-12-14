//! Stack: a plain-text spec sheet of tools, grouped by where they belong.

use dioxus::prelude::*;

use super::primitives::SectionHeader;
use super::tech_icons::tech_icon;
use crate::data::Locale;

/// Stack section: one row per group, with the tools in aligned columns and the
/// description underneath.
#[component]
pub fn StackSection() -> Element {
    let locale = use_context::<Locale>();
    rsx! {
        section {
            id: "stack",
            class: "scroll-mt-24 border-t border-hairline py-20 sm:py-28",
            "aria-labelledby": "stack-title",
            div { class: "mx-auto max-w-[1200px] px-6 sm:px-8 lg:px-12",
                SectionHeader {
                    id: Some("stack-title".to_string()),
                    title: locale.stack_section.title.to_string(),
                    intro: locale.stack_section.intro.to_string(),
                }

                div { class: "mt-10 border-t border-hairline",
                    for group in locale.stack_groups {
                        div {
                            key: "{group.label}",
                            class: "grid gap-4 border-b border-hairline py-7 sm:py-8 lg:grid-cols-[0.22fr_0.44fr_0.34fr] lg:items-start lg:gap-12",
                            h3 { class: "text-xs uppercase tracking-[0.18em] text-dim lg:pt-1",
                                "{group.label}"
                            }
                            ul { class: "grid grid-cols-2 gap-x-8 gap-y-2",
                                for item in group.items {
                                    li { class: "flex items-center gap-2.5 text-sm leading-relaxed text-ink",
                                        if let Some(icon) = tech_icon(item) {
                                            {icon}
                                        } else {
                                            span {
                                                class: "h-px w-3 shrink-0 bg-hairline",
                                                aria_hidden: "true",
                                            }
                                        }
                                        "{item}"
                                    }
                                }
                            }
                            p { class: "max-w-2xl text-sm leading-relaxed text-muted lg:pt-1",
                                "{group.description}"
                            }
                        }
                    }
                }
            }
        }
    }
}
