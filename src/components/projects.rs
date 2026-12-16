//! Selected work: large project rows with optional filters and a link to the
//! full work index.

use dioxus::prelude::*;

use super::icons::{Icon, IconName};
use super::languages::LanguageCoverage;
use super::primitives::ActionLink;
use crate::data::{Locale, Project, ProjectCategory};
use crate::logos;
use crate::screenshots;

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

/// Project list with optional category filters. Every project uses the same
/// large image-left layout. `limit` truncates the filtered list, which keeps
/// the home page short while the index page shows everything.
#[component]
pub fn ProjectList(
    projects: Vec<Project>,
    #[props(default = false)] show_filters: bool,
    #[props(default)] limit: Option<usize>,
    #[props(default = false)] show_all_link: bool,
    #[props(default = true)] show_result: bool,
    #[props(default = true)] show_subtitle: bool,
    #[props(default = true)] show_status: bool,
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
            for project in filtered() {
                ProjectRow {
                    key: "{project.slug}",
                    project,
                    show_result,
                    show_subtitle,
                    show_status,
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

/// One project row: a large screenshot with the case study text to the right.
#[component]
fn ProjectRow(
    project: Project,
    #[props(default = true)] show_result: bool,
    #[props(default = true)] show_subtitle: bool,
    #[props(default = true)] show_status: bool,
) -> Element {
    let ui = use_context::<Locale>().ui;
    let href = format!("/work/{}", project.slug);
    rsx! {
        Link {
            id: format!("project-card-{}", project.slug),
            to: href,
            class: "project-row group block w-full border-b border-hairline py-10 text-left",
            span { class: "grid gap-6 lg:grid-cols-[0.42fr_0.58fr] lg:items-center lg:gap-10",
                ProjectThumb { project }
                span { class: "block min-w-0",
                    if show_status {
                        span { class: "flex min-h-8 items-center gap-3",
                            if let Some(logo) = logos::for_project(project.slug) {
                                span { class: "flex h-8 w-8 shrink-0 items-center justify-center overflow-hidden",
                                    img {
                                        src: logo,
                                        alt: "",
                                        aria_hidden: "true",
                                        width: 32,
                                        height: 32,
                                        loading: "lazy",
                                        decoding: "async",
                                        class: "h-full w-full object-contain",
                                    }
                                }
                            }
                            span { class: "text-xs text-dim", "{project.status}" }
                        }
                    }
                    span {
                        class: if show_status {
                            "mt-2 flex items-center gap-3"
                        } else {
                            "flex items-center gap-3"
                        },
                        if !show_status {
                            if let Some(logo) = logos::for_project(project.slug) {
                                span { class: "flex h-8 w-8 shrink-0 items-center justify-center overflow-hidden",
                                    img {
                                        src: logo,
                                        alt: "",
                                        aria_hidden: "true",
                                        width: 32,
                                        height: 32,
                                        loading: "lazy",
                                        decoding: "async",
                                        class: "h-full w-full object-contain",
                                    }
                                }
                            }
                        }
                        h3 { class: "block max-w-2xl font-display text-3xl leading-tight text-ink transition-colors duration-150 group-hover:text-rust sm:text-4xl",
                            "{project.title}"
                        }
                    }
                    if show_subtitle {
                        span { class: "mt-2 block max-w-2xl text-sm text-dim", "{project.subtitle}" }
                    }
                    span { class: "mt-4 block max-w-2xl text-base leading-relaxed text-muted", "{project.summary}" }
                    if show_result {
                        span { class: "mt-4 flex items-start gap-3 text-sm leading-relaxed text-ink",
                            span { class: "mt-2 h-1.5 w-1.5 shrink-0 rounded-full bg-rust" }
                            span { "{project.result}" }
                        }
                    }
                    span { class: "mt-4 block text-sm text-dim",
                        for (index, tag) in project.tags.iter().enumerate() {
                            if index > 0 {
                                span { " · " }
                            }
                            span { "{tag}" }
                        }
                    }
                    LanguageCoverage {
                        slug: project.slug.to_string(),
                        with_label: true,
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
}

/// A screenshot thumbnail for project rows. Projects without a public site
/// fall back to a monogram so every row keeps the same visual rhythm.
#[component]
fn ProjectThumb(project: Project) -> Element {
    let locale = use_context::<Locale>();
    let ui = locale.ui;
    let shots = screenshots::for_slug(project.slug);
    let frame_class =
        "h-full w-full object-cover object-top transition-transform duration-500 group-hover:scale-[1.02]";

    if let Some(shot) = screenshots::cover(project.slug) {
        let alt = format!("{}: {}", ui.screenshot_label, project.title);
        let mut srcset = String::new();
        if let Some(mobile) = shots
            .iter()
            .find(|candidate| candidate.device == screenshots::Device::Mobile)
        {
            srcset.push_str(&format!("{} {}w, ", mobile.src, mobile.width));
        }
        if let Some(tablet) = shots
            .iter()
            .find(|candidate| candidate.device == screenshots::Device::Tablet)
        {
            srcset.push_str(&format!("{} {}w, ", tablet.src, tablet.width));
        }
        srcset.push_str(&format!("{} {}w", shot.src, shot.width));
        rsx! {
            div { class: "aspect-[16/10] w-full overflow-hidden border border-hairline bg-panel transition-colors duration-150 group-hover:border-rust",
                img {
                    src: shot.src,
                    srcset: "{srcset}",
                    sizes: "(min-width: 1024px) 42vw, 100vw",
                    alt,
                    width: shot.width,
                    height: shot.height,
                    loading: "lazy",
                    decoding: "async",
                    class: "{frame_class}",
                }
            }
        }
    } else {
        let initials: String = project
            .title
            .split(|character: char| character.is_whitespace() || character == '-')
            .filter_map(|word| word.chars().next())
            .take(3)
            .collect();
        rsx! {
            div { class: "grid aspect-[16/10] w-full place-items-center overflow-hidden border border-hairline bg-panel transition-colors duration-150 group-hover:border-rust",
                span { class: "font-display text-3xl text-dim transition-transform duration-500 group-hover:scale-[1.04]", "{initials}" }
            }
        }
    }
}
