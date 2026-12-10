//! Selected work: a featured project followed by compact rows, with optional
//! filters and a link to the full work index.

use dioxus::prelude::*;

use super::icons::{Icon, IconName};
use super::primitives::ActionLink;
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

/// Project list with optional category filters. The first visible project is
/// rendered as a larger feature. `limit` truncates the filtered list, which
/// keeps the home page short while the index page shows everything.
#[component]
pub fn ProjectList(
    projects: Vec<Project>,
    #[props(default = false)] show_filters: bool,
    #[props(default)] limit: Option<usize>,
    #[props(default = false)] show_all_link: bool,
) -> Element {
    let locale = use_context::<Locale>();
    let ui = locale.ui;
    let total = projects.len();
    let counts = ProjectCategory::FILTERS
        .iter()
        .map(|category| (*category, project_count(&projects, *category)))
        .collect::<Vec<_>>();
    let mut filter = use_signal(|| ProjectCategory::All);
    let filtered = use_memo(move || {
        let active = filter();
        let mut list = projects
            .iter()
            .copied()
            .filter(|project| active.matches(project))
            .collect::<Vec<Project>>();
        if let Some(limit) = limit {
            list.truncate(limit);
        }
        list
    });

    rsx! {
        if show_filters {
            div {
                class: "mt-8 flex flex-wrap items-center gap-x-5 gap-y-2",
                role: "group",
                aria_label: ui.filter_label,
                for (category, count) in counts {
                    button {
                        key: "{category.label(locale.lang)}",
                        r#type: "button",
                        class: "text-sm transition-colors duration-150 {filter_class(filter() == category)}",
                        aria_pressed: if filter() == category { "true" } else { "false" },
                        onclick: move |_| filter.set(category),
                        "{category.label(locale.lang)} ({count})"
                    }
                }
            }
        }

        div { class: "mt-10 border-t border-hairline",
            for (index, project) in filtered().into_iter().enumerate() {
                ProjectRow {
                    key: "{project.slug}",
                    project,
                    featured: index == 0,
                }
            }
        }

        if show_all_link {
            div { class: "mt-8",
                ActionLink {
                    label: format!("{} ({total})", ui.all_work),
                    href: "/work".to_string(),
                }
            }
        }
    }
}

/// One project row. The first result is rendered as a larger feature.
#[component]
fn ProjectRow(project: Project, featured: bool) -> Element {
    let ui = use_context::<Locale>().ui;
    let href = format!("/work/{}", project.slug);
    if featured {
        rsx! {
            a {
                id: format!("project-card-{}", project.slug),
                href: "{href}",
                class: "group block w-full border-b border-hairline py-10 text-left",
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
                                name: IconName::ArrowRight,
                                size: 15,
                                class: "text-dim transition-transform duration-150 group-hover:translate-x-0.5 group-hover:text-rust",
                            }
                        }
                    }
                }
            }
        }
    } else {
        rsx! {
            a {
                id: format!("project-card-{}", project.slug),
                href: "{href}",
                class: "group grid w-full gap-3 border-b border-hairline py-7 text-left sm:grid-cols-[0.34fr_0.66fr] sm:items-baseline sm:gap-8",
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
                            name: IconName::ArrowRight,
                            size: 15,
                            class: "shrink-0 text-dim transition-transform duration-150 group-hover:translate-x-0.5 group-hover:text-rust",
                        }
                    }
                }
            }
        }
    }
}
