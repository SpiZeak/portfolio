//! Stack: a short, plain-text list of tools, not a bento of chips.

use dioxus::prelude::*;

use super::primitives::SectionHeader;
use crate::data::Locale;

/// Stack section with four compact groups.
#[component]
pub fn StackSection() -> Element {
    let locale = use_context::<Locale>();
    rsx! {
        section {
            id: "stack",
            class: "scroll-mt-24 border-t border-hairline py-20 sm:py-28",
            div { class: "mx-auto max-w-[1200px] px-6 sm:px-8 lg:px-12",
                SectionHeader {
                    title: locale.stack_section.title.to_string(),
                    intro: locale.stack_section.intro.to_string(),
                }

                dl { class: "mt-10 border-t border-hairline",
                    for group in locale.stack_groups {
                        div {
                            key: "{group.label}",
                            class: "grid gap-2 border-b border-hairline py-5 sm:grid-cols-[0.22fr_0.78fr] sm:gap-6",
                            dt { class: "text-sm text-dim", "{group.label}" }
                            dd { class: "text-base text-ink",
                                for (index, item) in group.items.iter().enumerate() {
                                    if index > 0 {
                                        span { class: "text-dim", " · " }
                                    }
                                    span { "{item}" }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
