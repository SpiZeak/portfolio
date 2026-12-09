//! Native `<dialog>` detail view for a selected project. The dialog is
//! opened with `showModal()`, closes on Escape through `cancel`, and closes
//! on a backdrop click while clicks inside the content are stopped.

use dioxus::prelude::*;

use super::icons::{Icon, IconName};
use super::primitives::{ActionLink, ActionVariant};
use crate::data::{Locale, Project};

/// Dialog element id used by the tiny open call and `aria-labelledby`.
const DIALOG_ID: &str = "project-dialog";
const TITLE_ID: &str = "project-dialog-title";

/// Close the dialog and return focus to the row that opened it.
fn close_modal(slug: &'static str, on_close: EventHandler<()>) {
    let script =
        format!("setTimeout(() => document.getElementById('project-card-{slug}')?.focus(), 0)");
    let _ = document::eval(&script);
    on_close.call(());
}

#[component]
pub fn ProjectModal(project: Project, on_close: EventHandler<()>) -> Element {
    let ui = use_context::<Locale>().ui;
    use_effect(|| {
        let script = format!(
            "(() => {{ \
                const dialog = document.getElementById('{DIALOG_ID}'); \
                if (dialog && !dialog.open && typeof dialog.showModal === 'function') {{ \
                    dialog.showModal(); \
                }} else if (dialog && !dialog.open) {{ \
                    dialog.setAttribute('open', ''); \
                }} \
            }})();"
        );
        let _ = document::eval(&script);
    });

    rsx! {
        dialog {
            id: DIALOG_ID,
            class: "project-dialog",
            aria_labelledby: TITLE_ID,
            aria_modal: "true",
            oncancel: move |_| close_modal(project.slug, on_close),
            onclick: move |_| close_modal(project.slug, on_close),
            div {
                class: "max-h-[85dvh] overflow-y-auto p-6 sm:p-8",
                onclick: move |event| event.stop_propagation(),
                div { class: "flex items-start justify-between gap-6",
                    div {
                        p { class: "text-xs text-dim", "{project.status}" }
                        h3 {
                            id: TITLE_ID,
                            class: "mt-2 font-display text-3xl leading-tight text-ink",
                            "{project.title}"
                        }
                        p { class: "mt-2 text-sm text-muted", "{project.subtitle}" }
                    }
                    button {
                        r#type: "button",
                        class: "shrink-0 border border-hairline p-2 text-muted transition-colors duration-150 hover:border-rust hover:text-ink",
                        aria_label: ui.close_dialog,
                        autofocus: true,
                        onclick: move |_| close_modal(project.slug, on_close),
                        Icon { name: IconName::Close, size: 18 }
                    }
                }

                p { class: "mt-5 text-sm text-dim",
                    for (index, tag) in project.tags.iter().enumerate() {
                        if index > 0 {
                            span { " · " }
                        }
                        span { "{tag}" }
                    }
                }

                div { class: "mt-8 space-y-7",
                    div {
                        h4 { class: "font-display text-xl text-ink", "{ui.problem}" }
                        p { class: "mt-2 text-sm leading-relaxed text-ink/80", "{project.problem}" }
                    }
                    div {
                        h4 { class: "font-display text-xl text-ink", "{ui.solution}" }
                        p { class: "mt-2 text-sm leading-relaxed text-ink/80", "{project.solution}" }
                    }
                    div {
                        h4 { class: "font-display text-xl text-ink", "{ui.highlights}" }
                        ul { class: "mt-2 space-y-2",
                            for highlight in project.highlights {
                                li { key: "{highlight}", class: "flex items-start gap-2 text-sm leading-relaxed text-ink/80",
                                    Icon { name: IconName::Check, size: 15, class: "mt-0.5 text-rust" }
                                    span { "{highlight}" }
                                }
                            }
                        }
                    }
                    div {
                        h4 { class: "font-display text-xl text-ink", "{ui.links}" }
                        div { class: "mt-3 flex flex-wrap gap-x-6 gap-y-3",
                            for link in project.links {
                                ActionLink {
                                    key: "{link.href}",
                                    label: link.label.to_string(),
                                    href: link.href.to_string(),
                                    variant: ActionVariant::Text,
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
