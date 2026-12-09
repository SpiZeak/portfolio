//! Stack: a short, plain-text list of tools, not a bento of chips.

use dioxus::prelude::*;

use super::primitives::SectionHeader;
use crate::data::{STACK_GROUPS, STACK_SECTION};

/// Stack section with four compact groups.
#[component]
pub fn StackSection() -> Element {
    rsx! {
        section {
            id: "stack",
            class: "scroll-mt-24 border-t border-hairline py-20 sm:py-28",
            div { class: "mx-auto max-w-[1200px] px-6 sm:px-8 lg:px-12",
                SectionHeader {
                    title: STACK_SECTION.title.to_string(),
                    intro: STACK_SECTION.intro.to_string(),
                }

                dl { class: "mt-10 border-t border-hairline",
                    for group in STACK_GROUPS {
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
