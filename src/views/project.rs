//! Project detail page: case study, responsive screenshots, links, and
//! previous/next navigation.

use dioxus::prelude::*;

use crate::components::{
    ActionLink, ActionVariant, Breadcrumbs, Crumb, DeviceGallery, EleztaArchitecture, Icon,
    IconName, LanguageCoverage, PageMeta, RelatedNotes, SketchMcpCaseStudy,
};
use crate::data::Locale;
use crate::{logos, screenshots, seo, site_urls};

#[component]
pub fn ProjectPage(slug: String) -> Element {
    let locale = use_context::<Locale>();
    let ui = locale.ui;
    let site = locale.site;
    let projects = locale.projects;
    let Some(index) = projects.iter().position(|project| project.slug == slug) else {
        return rsx! {
            super::NotFound { segments: vec!["work".to_string(), slug] }
        };
    };

    let project = projects[index];
    let previous = projects[(index + projects.len() - 1) % projects.len()];
    let next = projects[(index + 1) % projects.len()];
    let screens = screenshots::for_slug(project.slug);
    let cover = screenshots::cover(project.slug);
    let og_image = cover.map(|shot| shot.src.to_string());
    let has_og_image = og_image.is_some();
    let og_image_alt = has_og_image.then(|| format!("{}: {}", ui.screenshot_label, project.title));
    let og_image_width = cover.map(|shot| shot.width);
    let og_image_height = cover.map(|shot| shot.height);
    let origin =
        site_urls::resolve_for_lang(&format!("/work/{}", project.slug), locale.lang).origin;
    let json_ld = seo::creative_work_json(&locale, &project, &origin);
    let category_line = project
        .categories
        .iter()
        .map(|category| category.label(locale.lang))
        .collect::<Vec<_>>()
        .join(" · ");
    let tag_line = project.tags.join(" · ");

    rsx! {
        article { key: "{slug}", class: "page-in pb-20 pt-28 sm:pb-28 sm:pt-36",
            PageMeta {
                title: format!("{} | {}", project.title, site.name),
                description: project.summary.to_string(),
                path: format!("/work/{}", project.slug),
                image: og_image,
                image_alt: og_image_alt,
                image_width: og_image_width,
                image_height: og_image_height,
                extra_json_ld: Some(json_ld),
            }
            div { class: "mx-auto max-w-[1200px] px-6 sm:px-8 lg:px-12",
                Breadcrumbs {
                    items: vec![
                        Crumb::link(ui.home, "/"),
                        Crumb::link(locale.projects_section.title, "/work"),
                        Crumb::current(project.title),
                    ],
                }

                header { class: "mt-8 grid gap-10 lg:grid-cols-[0.64fr_0.36fr] lg:gap-16",
                    div {
                        p { class: "text-xs text-dim", "{project.status} · {category_line}" }
                        div { class: "mt-3 flex items-center gap-4",
                            if let Some(logo) = logos::for_project(project.slug) {
                                div { class: "flex h-14 w-14 shrink-0 items-center justify-center overflow-hidden",
                                    img {
                                        src: logo,
                                        alt: "",
                                        aria_hidden: "true",
                                        width: 56,
                                        height: 56,
                                        decoding: "async",
                                        class: "h-full w-full object-contain",
                                    }
                                }
                            }
                            h1 { class: "min-w-0 max-w-3xl font-display text-5xl font-normal leading-[1.02] tracking-tight text-balance text-ink sm:text-6xl",
                                "{project.title}"
                            }
                        }
                        p { class: "mt-4 max-w-2xl text-base leading-relaxed text-muted sm:text-lg",
                            "{project.subtitle}"
                        }
                        p { class: "mt-6 max-w-2xl text-base leading-relaxed text-muted",
                            "{project.summary}"
                        }
                        dl {
                            class: "mt-6 grid max-w-xl grid-cols-2 gap-x-6 gap-y-4 border-y border-hairline py-4 sm:grid-cols-3",
                            aria_label: ui.project_at_a_glance,
                            div {
                                dt { class: "text-xs text-dim", "{ui.role}" }
                                dd { class: "mt-1 text-sm text-ink", "{project.role}" }
                            }
                            div {
                                dt { class: "text-xs text-dim", "{ui.period}" }
                                dd { class: "mt-1 text-sm text-ink", "{project.period}" }
                            }
                            div {
                                dt { class: "text-xs text-dim", "{ui.team}" }
                                dd { class: "mt-1 text-sm text-ink", "{project.team}" }
                            }
                        }
                        p { class: "mt-5 text-sm text-dim", "{tag_line}" }
                        LanguageCoverage {
                            slug: project.slug.to_string(),
                            with_label: true,
                        }
                    }

                    aside { class: "lg:pt-1",
                        h2 { class: "text-xs text-dim", "{ui.links}" }
                        div { class: "mt-4 flex flex-col items-start gap-3",
                            for (index, link) in project.links.iter().enumerate() {
                                ActionLink {
                                    key: "{link.href}",
                                    label: link.label.to_string(),
                                    href: link.href.to_string(),
                                    variant: if index == 0 { ActionVariant::Primary } else { ActionVariant::Text },
                                }
                            }
                        }
                    }
                }

                div { class: "mt-10 border-l-2 border-rust bg-panel/40 px-5 py-4 sm:px-6",
                    p { class: "text-xs text-dim", "{ui.result}" }
                    p { class: "mt-2 max-w-3xl text-base leading-relaxed text-ink", "{project.result}" }
                }

                if !screens.is_empty() {
                    section {
                        class: "mt-14 border-t border-hairline pt-10",
                        aria_labelledby: "screenshots-title",
                        h2 {
                            id: "screenshots-title",
                            class: "scroll-mt-28 font-display text-3xl leading-tight text-ink",
                            "{ui.screenshots_heading}"
                        }
                        p { class: "mt-2 max-w-xl text-sm leading-relaxed text-muted",
                            "{ui.screenshots_intro}"
                        }
                        DeviceGallery { project }
                    }
                }

                if project.slug == "elezta" {
                    EleztaArchitecture {}
                }

                if project.slug == "sketch-mcp-server" {
                    SketchMcpCaseStudy {}
                }

                div { class: "mt-16 grid gap-10 border-t border-hairline pt-10 lg:grid-cols-[0.36fr_0.64fr] lg:gap-16",
                    div {
                        h2 { class: "font-display text-2xl text-ink", "{ui.problem}" }
                        p { class: "mt-3 text-base leading-relaxed text-muted", "{project.problem}" }
                    }
                    div {
                        h2 { class: "font-display text-2xl text-ink", "{ui.solution}" }
                        p { class: "mt-3 text-base leading-relaxed text-muted", "{project.solution}" }
                    }
                }

                section {
                    class: "mt-12 border-t border-hairline pt-10",
                    aria_labelledby: "highlights-title",
                    h2 {
                        id: "highlights-title",
                        class: "scroll-mt-28 font-display text-2xl text-ink",
                        "{ui.highlights}"
                    }
                    ul { class: "mt-4 grid gap-3 sm:grid-cols-2 sm:gap-x-10",
                        for highlight in project.highlights {
                            li {
                                key: "{highlight}",
                                class: "flex items-start gap-3 text-sm leading-relaxed text-muted",
                                Icon { name: IconName::Check, size: 16, class: "mt-0.5 text-rust" }
                                span { "{highlight}" }
                            }
                        }
                    }
                }

                RelatedNotes {
                    ids: project.related_notes.iter().map(|id| id.to_string()).collect(),
                }

                if project.is_open_source() {
                    div { class: "mt-12 flex flex-col gap-4 border-t border-hairline pt-6 sm:flex-row sm:items-center sm:justify-between sm:gap-8",
                        p { class: "max-w-xl text-sm leading-relaxed text-muted",
                            "{ui.support_open_source}"
                        }
                        a {
                            href: "{site.kofi_url}",
                            target: "_blank",
                            rel: "noopener noreferrer",
                            class: "inline-flex shrink-0 items-center gap-1.5 text-sm text-ink transition-colors duration-150 hover:text-rust",
                            Icon { name: IconName::Coffee, size: 15 }
                            "{ui.support_on_kofi}"
                            span { class: "sr-only", " ({ui.opens_in_new_tab})" }
                        }
                    }
                }

                nav {
                    class: "mt-16 grid gap-6 border-t border-hairline pt-8 sm:grid-cols-2",
                    aria_label: ui.project_navigation,
                    Link {
                        to: format!("/work/{}", previous.slug),
                        class: "group border border-hairline p-5 transition-colors duration-150 hover:border-rust hover:bg-panel/40",
                        span { class: "flex items-center gap-2 text-xs text-dim",
                            Icon { name: IconName::ArrowLeft, size: 14, class: "transition duration-150 group-hover:-translate-x-0.5 group-hover:text-rust" }
                            "{ui.previous_project}"
                        }
                        span { class: "mt-2 block font-display text-2xl leading-tight text-ink transition-colors duration-150 group-hover:text-rust",
                            "{previous.title}"
                        }
                    }
                    Link {
                        to: format!("/work/{}", next.slug),
                        class: "group border border-hairline p-5 text-right transition-colors duration-150 hover:border-rust hover:bg-panel/40",
                        span { class: "flex items-center justify-end gap-2 text-xs text-dim",
                            "{ui.next_project}"
                            Icon { name: IconName::ArrowRight, size: 14, class: "transition duration-150 group-hover:translate-x-0.5 group-hover:text-rust" }
                        }
                        span { class: "mt-2 block font-display text-2xl leading-tight text-ink transition-colors duration-150 group-hover:text-rust",
                            "{next.title}"
                        }
                    }
                }
            }
        }
    }
}
