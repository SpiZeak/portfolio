//! Experience and education: the compact career timeline on the about page.
//!
//! Employment, ventures, and projects share one rail. The marker tells them
//! apart without adding a second column: filled for employment, ringed for a
//! venture, hollow for a project.

use dioxus::prelude::*;

use crate::data::{Education, Experience, ExperienceKind, Locale};
use crate::logos;

/// Work history and education for the biography page.
#[component]
pub fn ExperienceSection() -> Element {
    let locale = use_context::<Locale>();
    let ui = locale.ui;
    let bio = locale.bio;

    rsx! {
        section {
            id: "experience",
            class: "mt-16 border-t border-hairline pt-16 sm:mt-20 sm:pt-20",
            "aria-labelledby": "experience-title",
            div { class: "grid gap-12 lg:grid-cols-[0.62fr_0.38fr] lg:gap-16",
                div {
                    h2 {
                        id: "experience-title",
                        class: "font-display text-3xl leading-tight text-ink sm:text-4xl",
                        "{ui.experience}"
                    }
                    ol { class: "mt-8 border-t border-hairline",
                        for entry in bio.experience {
                            ExperienceRow {
                                key: "{entry.company}-{entry.period}",
                                entry: *entry,
                            }
                        }
                    }
                    p { class: "mt-6 max-w-2xl text-sm leading-relaxed text-dim",
                        "{bio.earlier_work}"
                    }
                }

                div {
                    h2 {
                        id: "education-title",
                        class: "font-display text-3xl leading-tight text-ink sm:text-4xl",
                        "{ui.education}"
                    }
                    ol { class: "mt-8 border-t border-hairline",
                        for entry in bio.education {
                            EducationRow {
                                key: "{entry.school}",
                                entry: *entry,
                            }
                        }
                    }
                }
            }
        }
    }
}

/// One employment, venture, or project row.
#[component]
fn ExperienceRow(entry: Experience) -> Element {
    let ui = use_context::<Locale>().ui;

    rsx! {
        li { class: "grid gap-3 border-b border-hairline py-5 sm:grid-cols-[0.26fr_0.74fr] sm:gap-6",
            div { class: "flex items-center gap-2.5 sm:items-start sm:pt-1",
                span {
                    class: marker_class(entry.kind),
                    "aria-hidden": "true",
                }
                span { class: "text-sm text-dim", "{entry.period}" }
            }
            div {
                div { class: "flex flex-wrap items-center gap-x-3 gap-y-2",
                    CompanyMark { name: entry.company.to_string() }
                    div { class: "min-w-0",
                        p { class: "text-base text-ink", "{entry.role}" }
                        p { class: "mt-0.5 text-sm text-dim",
                            "{entry.company}"
                            if !entry.location.is_empty() {
                                span { " · {entry.location}" }
                            }
                        }
                    }
                    if entry.current {
                        span { class: "shrink-0 rounded-full border border-rust/40 px-2.5 py-0.5 text-xs text-rust sm:ml-auto",
                            "{ui.present}"
                        }
                    }
                    if entry.kind == ExperienceKind::Project {
                        span { class: "shrink-0 rounded-full border border-hairline px-2.5 py-0.5 text-xs text-dim sm:ml-auto",
                            "{ui.project}"
                        }
                    }
                }
                p { class: "mt-2 text-sm leading-relaxed text-muted", "{entry.summary}" }
            }
        }
    }
}

/// One education row with its selected projects.
#[component]
fn EducationRow(entry: Education) -> Element {
    let ui = use_context::<Locale>().ui;

    rsx! {
        li { class: "border-b border-hairline py-5",
            p { class: "text-sm text-dim", "{entry.period}" }
            div { class: "mt-2 flex items-center gap-3",
                CompanyMark { name: entry.school.to_string() }
                div {
                    p { class: "text-base text-ink", "{entry.school}" }
                    p { class: "mt-0.5 text-sm text-dim", "{entry.programme}" }
                }
            }
            if !entry.summary.is_empty() {
                p { class: "mt-2 text-sm leading-relaxed text-muted", "{entry.summary}" }
            }
            if !entry.projects.is_empty() {
                div { class: "mt-3",
                    p { class: "text-xs uppercase tracking-[0.18em] text-dim",
                        "{ui.selected_projects}"
                    }
                    ul { class: "mt-2 flex flex-wrap gap-x-4 gap-y-1",
                        for project in entry.projects {
                            li { key: "{project.label}",
                                if let Some(href) = project.href {
                                    a {
                                        href,
                                        target: "_blank",
                                        rel: "noopener noreferrer",
                                        class: "text-sm text-ink underline decoration-hairline underline-offset-4 hover:decoration-rust",
                                        "{project.label}"
                                    }
                                } else {
                                    span { class: "text-sm text-muted", "{project.label}" }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// Company mark with a typographic fallback for companies without an asset.
#[component]
fn CompanyMark(name: String) -> Element {
    let letter = name
        .chars()
        .next()
        .map(|character| character.to_uppercase().collect::<String>())
        .unwrap_or_default();

    rsx! {
        if let Some(logo) = logos::for_company(&name) {
            span { class: "flex h-7 w-7 shrink-0 items-center justify-center overflow-hidden",
                img {
                    src: logo,
                    alt: "",
                    aria_hidden: "true",
                    width: 28,
                    height: 28,
                    loading: "lazy",
                    decoding: "async",
                    class: "h-full w-full object-contain",
                }
            }
        } else {
            span {
                class: "grid h-7 w-7 shrink-0 place-items-center border border-hairline font-display text-sm leading-none text-ink",
                "aria-hidden": "true",
                "{letter}"
            }
        }
    }
}

/// Rail marker for each experience kind.
fn marker_class(kind: ExperienceKind) -> &'static str {
    match kind {
        ExperienceKind::Employment => "mt-1.5 h-2 w-2 shrink-0 rounded-full bg-rust",
        ExperienceKind::Venture => {
            "mt-1.5 h-2 w-2 shrink-0 rounded-full bg-rust ring-2 ring-rust/30"
        }
        ExperienceKind::Project => "mt-1.5 h-2 w-2 shrink-0 rounded-full border border-rust",
    }
}
