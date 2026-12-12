//! Stack: a short, plain-text list of tools, not a bento of chips.

use dioxus::prelude::*;

use super::primitives::{Section, SectionHeader};
use crate::data::Locale;

/// Stack section with four compact groups.
#[component]
pub fn StackSection() -> Element {
    let locale = use_context::<Locale>();
    rsx! {
        Section {
            id: Some("stack".to_string()),
            index: "01",
            label: locale.stack_section.title.to_string(),
            SectionHeader {
                title: locale.stack_section.title.to_string(),
                intro: locale.stack_section.intro.to_string(),
            }

            dl { class: "mt-10 border-t border-hairline",
                for group in locale.stack_groups {
                    div {
                        key: "{group.label}",
                        class: "grid gap-2 border-b border-hairline py-6 sm:grid-cols-[0.22fr_0.78fr] sm:gap-6",
                        dt { class: "text-sm text-dim", "{group.label}" }
                        dd {
                            p { class: "text-base text-ink",
                                for (index, item) in group.items.iter().enumerate() {
                                    if index > 0 {
                                        span { class: "text-dim", " · " }
                                    }
                                    span { "{item}" }
                                }
                            }
                            p { class: "mt-2 max-w-2xl text-sm leading-relaxed text-muted",
                                "{group.description}"
                            }
                        }
                    }
                }
            }
        }
    }
}
