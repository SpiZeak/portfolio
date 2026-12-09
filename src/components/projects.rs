//! Selected work: a featured project followed by compact rows, with filters
//! and a native dialog for the full write-up.

use dioxus::prelude::*;

use super::icons::{Icon, IconName};
use super::primitives::SectionHeader;
use super::project_modal::ProjectModal;
use crate::data::{Locale, Project, ProjectCategory};

/// Number of projects matching a category filter.
fn project_count(projects: &[Project], category: ProjectCategory) -> usize {
    projects
        .iter()
        .filter(|project| category.matches(project))
        .count()
}

/// Filter link tone for the active and inactive states.
fn filter_class(active: bool) -> &'static str {
    if active {
        "text-ink underline decoration-rust underline-offset-4"
    } else {
        "text-muted hover:text-ink"
    }
}

#[component]
pub fn ProjectsGrid() -> Element {
    let locale = use_context::<Locale>();
    let ui = locale.ui;
    let mut filter = use_signal(|| ProjectCategory::All);
    let filtered = use_memo(move || {
        let active = filter();
        locale
            .projects
            .iter()
            .copied()
            .filter(|project| active.matches(project))
            .collect::<Vec<Project>>()
    });
    let mut selected = use_signal(|| None::<Project>);

    rsx! {
        section {
            id: "work",
            class: "scroll-mt-24 border-t border-hairline py-20 sm:py-28",
            div { class: "mx-auto max-w-[1200px] px-6 sm:px-8 lg:px-12",
                SectionHeader {
                    title: locale.projects_section.title.to_string(),
                    intro: locale.projects_section.intro.to_string(),
                }

                div {
                    class: "mt-8 flex flex-wrap items-center gap-x-5 gap-y-2",
                    role: "group",
                    aria_label: ui.filter_label,
                    for category in ProjectCategory::FILTERS.iter().copied() {
                        button {
                            key: "{category.label(locale.lang)}",
                            r#type: "button",
                            class: "text-sm transition-colors duration-150 {filter_class(filter() == category)}",
                            aria_pressed: if filter() == category { "true" } else { "false" },
                            onclick: move |_| filter.set(category),
                            "{category.label(locale.lang)} ({project_count(locale.projects, category)})"
                        }
                    }
                }

                div { class: "mt-10 border-t border-hairline",
                    for (index, project) in filtered().into_iter().enumerate() {
                        ProjectRow {
                            key: "{project.slug}",
                            project,
                            featured: index == 0,
                            on_open: move |project| selected.set(Some(project)),
                        }
                    }
                }
            }

            if let Some(project) = selected() {
                ProjectModal {
                    project,
                    on_close: move |_| selected.set(None),
                }
            }
        }
    }
}

/// One project row. The first result is rendered as a larger feature.
#[component]
fn ProjectRow(project: Project, featured: bool, on_open: EventHandler<Project>) -> Element {
    let ui = use_context::<Locale>().ui;
    if featured {
        rsx! {
            button {
                id: format!("project-card-{}", project.slug),
                r#type: "button",
                class: "group block w-full border-b border-hairline py-10 text-left",
                aria_haspopup: "dialog",
                onclick: move |_| on_open.call(project),
                span { class: "sr-only", "{ui.view_project}: " }
                span { class: "grid gap-6 lg:grid-cols-[0.62fr_0.38fr] lg:gap-12",
                    span { class: "block",
                        span { class: "block text-xs text-dim", "{project.status}" }
                        span { class: "mt-2 block max-w-2xl font-display text-3xl leading-tight text-ink transition-colors duration-150 group-hover:text-rust sm:text-4xl",
                            "{project.title}"
                        }
                        span { class: "mt-4 block max-w-2xl text-base leading-relaxed text-muted", "{project.summary}" }
                    }
                    span { class: "block lg:pt-1",
                        span { class: "block text-sm text-dim", "{project.subtitle}" }
                        span { class: "mt-3 block text-sm text-muted",
                            for (index, tag) in project.tags.iter().enumerate() {
                                if index > 0 {
                                    span { " · " }
                                }
                                span { "{tag}" }
                            }
                        }
                        span { class: "mt-6 inline-flex items-center gap-2 text-sm text-ink",
                            "{ui.view_project}"
                            Icon {
                                name: IconName::ArrowUpRight,
                                size: 15,
                                class: "text-dim transition-colors duration-150 group-hover:text-rust",
                            }
                        }
                    }
                }
            }
        }
    } else {
        rsx! {
            button {
                id: format!("project-card-{}", project.slug),
                r#type: "button",
                class: "group grid w-full gap-3 border-b border-hairline py-7 text-left sm:grid-cols-[0.34fr_0.66fr] sm:items-baseline sm:gap-8",
                aria_haspopup: "dialog",
                onclick: move |_| on_open.call(project),
                span { class: "sr-only", "{ui.view_project}: " }
                span { class: "block",
                    span { class: "block text-xs text-dim", "{project.status}" }
                    span { class: "mt-1 block font-display text-2xl leading-tight text-ink transition-colors duration-150 group-hover:text-rust",
                        "{project.title}"
                    }
                }
                span { class: "block",
                    span { class: "block text-sm leading-relaxed text-muted", "{project.summary}" }
                    span { class: "mt-3 flex items-baseline justify-between gap-4",
                        span { class: "block text-sm text-dim",
                            for (index, tag) in project.tags.iter().enumerate() {
                                if index > 0 {
                                    span { " · " }
                                }
                                span { "{tag}" }
                            }
                        }
                        Icon {
                            name: IconName::ArrowUpRight,
                            size: 15,
                            class: "shrink-0 text-dim transition-colors duration-150 group-hover:text-rust",
                        }
                    }
                }
            }
        }
    }
}
