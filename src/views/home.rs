use dioxus::prelude::*;

use crate::components::{
    ActionLink, ActionVariant, Hero, Icon, IconName, NotesList, PageMeta, ProjectList,
    SectionHeader,
};
use crate::data::Locale;
use crate::logos;

/// The home view: a hub that introduces the work and links to the deeper pages.
/// `Shell` wraps this in the `main` landmark.
#[component]
pub fn Home() -> Element {
    let locale = use_context::<Locale>();
    let site = locale.site;
    let ui = locale.ui;
    let venture_names = locale
        .groups
        .iter()
        .map(|group| group.name)
        .collect::<Vec<_>>()
        .join(" · ");
    let mut projects = locale.projects.to_vec();
    projects.push(*locale.devwp_project);

    rsx! {
        PageMeta {
            title: format!("{} | {}", site.name, site.role),
            description: site.subheadline.to_string(),
            path: "/".to_string(),
        }
        Hero {}

        section {
            id: "work",
            class: "border-t border-hairline py-20 sm:py-28",
            div { class: "mx-auto max-w-[1200px] px-6 sm:px-8 lg:px-12",
                SectionHeader {
                    title: locale.projects_section.title.to_string(),
                    intro: locale.projects_section.intro.to_string(),
                }
                ProjectList {
                    projects,
                    limit: Some(3),
                    show_all_link: true,
                }
            }
        }

        section { class: "border-t border-hairline py-20 sm:py-28",
            div { class: "mx-auto max-w-[1200px] px-6 sm:px-8 lg:px-12",
                h2 { class: "font-display text-4xl font-normal leading-[1.05] tracking-tight text-balance text-ink sm:text-5xl",
                    "{ui.current_focus}"
                }
                div { class: "mt-10 grid gap-6 lg:grid-cols-2",
                    Link {
                        to: "/work/devwp",
                        class: "group block border border-hairline bg-panel p-6 transition-colors duration-150 hover:border-rust sm:p-8",
                        p { class: "text-xs uppercase tracking-[0.18em] text-rust", "{locale.devwp.release_line}" }
                        div { class: "mt-4 flex items-center gap-3",
                            span { class: "flex h-12 w-12 shrink-0 items-center justify-center overflow-hidden",
                                img {
                                    src: logos::DEVWP,
                                    alt: "",
                                    aria_hidden: "true",
                                    width: 48,
                                    height: 48,
                                    decoding: "async",
                                    class: "h-full w-full object-contain",
                                }
                            }
                            h3 { class: "font-display text-3xl leading-tight text-ink transition-colors duration-150 group-hover:text-rust",
                                "{locale.devwp_section.title}"
                            }
                        }
                        p { class: "mt-3 max-w-md text-sm leading-relaxed text-muted",
                            "{locale.devwp_section.intro}"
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
                    Link {
                        to: "/ventures",
                        class: "group block border border-hairline bg-panel p-6 transition-colors duration-150 hover:border-rust sm:p-8",
                        p { class: "text-xs uppercase tracking-[0.18em] text-rust", "{venture_names}" }
                        h3 { class: "mt-4 font-display text-3xl leading-tight text-ink transition-colors duration-150 group-hover:text-rust",
                            "{locale.groups_section.title}"
                        }
                        p { class: "mt-3 max-w-md text-sm leading-relaxed text-muted",
                            "{locale.groups_section.intro}"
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

        section { class: "border-t border-hairline py-20 sm:py-28",
            div { class: "mx-auto max-w-[1200px] px-6 sm:px-8 lg:px-12",
                SectionHeader {
                    title: locale.notes_section.title.to_string(),
                    intro: locale.notes_section.intro.to_string(),
                }
                div { class: "mt-10",
                    NotesList {
                        notes: locale.notes.to_vec(),
                        limit: Some(3),
                        show_all_link: true,
                    }
                }
            }
        }

        section { class: "border-t border-hairline py-20 sm:py-28",
            div { class: "mx-auto max-w-[1200px] px-6 sm:px-8 lg:px-12",
                div { class: "grid gap-12 lg:grid-cols-[0.36fr_0.64fr] lg:gap-16",
                    SectionHeader {
                        title: locale.connect_section.title.to_string(),
                        intro: locale.connect_section.intro.to_string(),
                    }
                    div { class: "border-y border-hairline py-8",
                        p { class: "text-xs uppercase tracking-[0.18em] text-dim", "{ui.support}" }
                        a {
                            href: "mailto:{site.email}",
                            class: "mt-3 inline-flex items-center gap-1.5 text-sm text-ink underline decoration-hairline underline-offset-4 transition-colors duration-150 hover:decoration-rust",
                            Icon { name: IconName::Mail, size: 15, class: "text-dim" }
                            "{site.email}"
                        }
                        p { class: "mt-6 text-xs uppercase tracking-[0.18em] text-dim", "{ui.contact_consulting}" }
                        div { class: "mt-3",
                            ActionLink {
                                label: ui.discuss_with_osolo.to_string(),
                                href: locale.consulting.url.to_string(),
                                variant: ActionVariant::Primary,
                                new_tab_note: ui.opens_in_new_tab.to_string(),
                            }
                        }
                    }
                }
            }
        }
    }
}
