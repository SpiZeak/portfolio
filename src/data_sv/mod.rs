//! Swedish content, served at `max.trewhitt.se`.
//!
//! This module mirrors the shape of [`crate::data`]. The typed structs and the
//! content contract live in `data.rs`; here we only supply Swedish copies of
//! every string so the same components can render either language.

pub mod content;
pub mod projects;

use crate::data::{Lang, Locale};

/// Swedish content, served at `max.trewhitt.se`.
pub const SV: Locale = Locale {
    lang: Lang::Sv,
    site: &content::SITE,
    nav_links: content::NAV_LINKS,
    hero_ctas: content::HERO_CTAS,
    devwp_section: &content::DEVWP_SECTION,
    devwp: &content::DEVWP,
    template: &content::TEMPLATE,
    notes: content::NOTES,
    notes_section: &content::NOTES_SECTION,
    groups_section: &content::GROUPS_SECTION,
    groups: content::GROUPS,
    toolbox_section: &content::TOOLBOX_SECTION,
    technologies: content::TECHNOLOGIES,
    projects_section: &projects::PROJECTS_SECTION,
    projects: projects::PROJECTS,
    devwp_project: &content::DEVWP_PROJECT,
    stack_section: &content::STACK_SECTION,
    stack_groups: content::STACK_GROUPS,
    connect_section: &content::CONNECT_SECTION,
    consulting: &content::CONSULTING,
    bio: &content::BIO,
    connect_links: content::CONNECT_LINKS,
    ui: &content::UI,
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::EN;

    #[test]
    fn swedish_locale_selects_swedish() {
        assert_eq!(SV.lang, Lang::Sv);
        assert_eq!(SV.site.website_url, "https://max.trewhitt.se");
        assert_eq!(SV.ui.source, "Källkod");
    }

    #[test]
    fn swedish_content_mirrors_english_shape() {
        assert_eq!(SV.nav_links.len(), EN.nav_links.len());
        assert_eq!(SV.hero_ctas.len(), EN.hero_ctas.len());
        assert_eq!(SV.notes.len(), EN.notes.len());
        assert_eq!(SV.groups.len(), EN.groups.len());
        assert_eq!(SV.stack_groups.len(), EN.stack_groups.len());
        assert_eq!(SV.connect_links.len(), EN.connect_links.len());
        assert_eq!(SV.bio.paragraphs.len(), EN.bio.paragraphs.len());
        assert_eq!(SV.bio.facts.len(), EN.bio.facts.len());
        assert_eq!(SV.bio.experience.len(), EN.bio.experience.len());
        assert_eq!(SV.bio.education.len(), EN.bio.education.len());
        assert_eq!(SV.projects.len(), EN.projects.len());
        assert_eq!(SV.devwp_project.slug, EN.devwp_project.slug);
        assert_eq!(SV.devwp_project.links.len(), EN.devwp_project.links.len());
        assert_eq!(SV.devwp.capabilities.len(), EN.devwp.capabilities.len());
        assert_eq!(SV.devwp.screenshots.len(), EN.devwp.screenshots.len());
        assert_eq!(SV.template.id, EN.template.id);
        assert_eq!(SV.template.quick_start.len(), EN.template.quick_start.len());
        assert_eq!(SV.template.built_with.len(), EN.template.built_with.len());
        for (sv, en) in SV
            .template
            .built_with
            .iter()
            .zip(EN.template.built_with.iter())
        {
            assert_eq!(sv.href, en.href);
        }
    }

    #[test]
    fn swedish_projects_keep_english_slugs_and_links() {
        for (sv, en) in SV.projects.iter().zip(EN.projects.iter()) {
            assert_eq!(sv.slug, en.slug);
            assert_eq!(sv.categories, en.categories);
            assert_eq!(sv.related_notes, en.related_notes);
            assert_eq!(sv.links.len(), en.links.len());
            for (sv_link, en_link) in sv.links.iter().zip(en.links.iter()) {
                assert_eq!(sv_link.href, en_link.href);
            }
        }
    }

    #[test]
    fn swedish_groups_mirror_english_structure() {
        for (sv, en) in SV.groups.iter().zip(EN.groups.iter()) {
            assert_eq!(sv.name, en.name);
            assert_eq!(sv.facts.len(), en.facts.len());
            assert_eq!(sv.focus.len(), en.focus.len());
            assert_eq!(sv.related.len(), en.related.len());
            assert_eq!(sv.links.len(), en.links.len());
            for (sv_link, en_link) in sv.related.iter().zip(en.related.iter()) {
                assert_eq!(sv_link.href, en_link.href);
            }
            for (sv_link, en_link) in sv.links.iter().zip(en.links.iter()) {
                assert_eq!(sv_link.href, en_link.href);
            }
        }
    }

    #[test]
    fn swedish_experience_mirrors_english_structure() {
        for (sv, en) in SV.bio.experience.iter().zip(EN.bio.experience.iter()) {
            assert_eq!(sv.company, en.company);
            assert_eq!(sv.current, en.current);
        }
        for (sv, en) in SV.bio.education.iter().zip(EN.bio.education.iter()) {
            assert_eq!(sv.projects, en.projects);
        }
    }

    #[test]
    fn swedish_technologies_mirror_english_structure() {
        assert_eq!(SV.technologies.len(), EN.technologies.len());
        for (sv, en) in SV.technologies.iter().zip(EN.technologies.iter()) {
            assert_eq!(sv.slug, en.slug);
            assert_eq!(sv.facts.len(), en.facts.len());
            assert_eq!(sv.sections.len(), en.sections.len());
            assert_eq!(sv.related.len(), en.related.len());
            assert_eq!(sv.links.len(), en.links.len());
            for (sv_section, en_section) in sv.sections.iter().zip(en.sections.iter()) {
                assert_eq!(sv_section.points.len(), en_section.points.len());
            }
            for (sv_link, en_link) in sv.related.iter().zip(en.related.iter()) {
                assert_eq!(sv_link.href, en_link.href);
            }
            for (sv_link, en_link) in sv.links.iter().zip(en.links.iter()) {
                assert_eq!(sv_link.href, en_link.href);
            }
        }
    }

    #[test]
    fn technologies_are_complete_and_links_resolve() {
        for locale in [EN, SV] {
            for technology in locale.technologies {
                assert!(!technology.name.is_empty(), "{}", technology.slug);
                assert!(!technology.monogram.is_empty(), "{}", technology.slug);
                assert!(!technology.eyebrow.is_empty(), "{}", technology.slug);
                assert!(!technology.tagline.is_empty(), "{}", technology.slug);
                assert!(!technology.intro.is_empty(), "{}", technology.slug);
                assert!(!technology.facts.is_empty(), "{}", technology.slug);
                assert!(!technology.sections.is_empty(), "{}", technology.slug);
                assert!(!technology.related.is_empty(), "{}", technology.slug);
                assert!(!technology.links.is_empty(), "{}", technology.slug);

                for section in technology.sections {
                    assert!(!section.title.is_empty(), "{}", technology.slug);
                    assert!(!section.body.is_empty(), "{}", technology.slug);
                }

                for link in technology.related {
                    let slug = link.href.strip_prefix("/work/").unwrap_or_else(|| {
                        panic!(
                            "{} has non-work related link {}",
                            technology.slug, link.href
                        )
                    });
                    assert!(
                        locale.projects.iter().any(|project| project.slug == slug)
                            || locale.devwp_project.slug == slug,
                        "{} points at missing project {slug}",
                        technology.slug
                    );
                }

                for link in technology.links {
                    assert!(
                        link.href.starts_with("https://"),
                        "{} has non-https link {}",
                        technology.slug,
                        link.href
                    );
                }
            }
        }
    }

    #[test]
    fn ventures_content_is_complete_and_links_resolve() {
        for locale in [EN, SV] {
            for group in locale.groups {
                assert!(!group.role.is_empty(), "{}", group.name);
                assert!(!group.summary.is_empty(), "{}", group.name);
                assert!(!group.description.is_empty(), "{}", group.name);
                assert!(!group.facts.is_empty(), "{}", group.name);
                assert!(!group.focus.is_empty(), "{}", group.name);
                assert!(!group.related.is_empty(), "{}", group.name);
                assert!(!group.links.is_empty(), "{}", group.name);

                for link in group.related {
                    if let Some(slug) = link.href.strip_prefix("/work/") {
                        assert!(
                            locale.projects.iter().any(|project| project.slug == slug)
                                || locale.devwp_project.slug == slug,
                            "{} points at missing project {slug}",
                            group.name
                        );
                    } else if let Some(id) = link.href.strip_prefix("/notes/") {
                        assert!(
                            locale.notes.iter().any(|note| note.id == id),
                            "{} points at missing note {id}",
                            group.name
                        );
                    } else {
                        assert_eq!(link.href, "/work", "{}", group.name);
                    }
                }
            }
        }
    }

    #[test]
    fn every_project_has_metadata_and_valid_related_notes() {
        for project in EN.projects.iter().chain(std::iter::once(EN.devwp_project)) {
            assert!(!project.role.is_empty(), "{}", project.slug);
            assert!(!project.period.is_empty(), "{}", project.slug);
            assert!(!project.team.is_empty(), "{}", project.slug);
            assert!(!project.result.is_empty(), "{}", project.slug);
            for id in project.related_notes {
                assert!(
                    EN.notes.iter().any(|note| note.id == *id),
                    "{} points at missing note {id}",
                    project.slug
                );
            }
        }
    }

    #[test]
    fn sitemaps_cover_every_route() {
        let en = include_str!("../../public/sitemap-en.xml");
        let sv = include_str!("../../public/sitemap-sv.xml");
        let robots_en = include_str!("../../public/robots-en.txt");
        let robots_sv = include_str!("../../public/robots-sv.txt");

        assert!(robots_en.contains("Sitemap: https://max.trewhitt.au/sitemap.xml"));
        assert!(robots_sv.contains("Sitemap: https://max.trewhitt.se/sitemap.xml"));

        for (sitemap, origin) in [
            (en, "https://max.trewhitt.au"),
            (sv, "https://max.trewhitt.se"),
        ] {
            assert!(!sitemap.contains("https://trewhitt.au"));
            assert!(!sitemap.contains("https://trewhitt.se"));
            assert!(!sitemap.contains("x-default\" href=\"https://max.trewhitt.au"));
            for path in [
                "/",
                "/work",
                "/work/devwp",
                "/ventures",
                "/notes",
                "/about",
                "/contact",
            ] {
                let url = if path == "/" {
                    origin.to_string()
                } else {
                    format!("{origin}{path}")
                };
                assert!(
                    sitemap.contains(&format!("<loc>{url}</loc>")),
                    "missing {url}"
                );
            }
            for project in EN.projects {
                let url = format!("{origin}/work/{}", project.slug);
                assert!(
                    sitemap.contains(&format!("<loc>{url}</loc>")),
                    "missing {url}"
                );
            }
            for note in EN.notes {
                let url = format!("{origin}/notes/{}", note.id);
                assert!(
                    sitemap.contains(&format!("<loc>{url}</loc>")),
                    "missing {url}"
                );
            }
            for technology in EN.technologies {
                let url = format!("{origin}/stack/{}", technology.slug);
                assert!(
                    sitemap.contains(&format!("<loc>{url}</loc>")),
                    "missing {url}"
                );
            }
        }
    }

    #[test]
    fn note_ids_are_unique() {
        for (index, note) in EN.notes.iter().enumerate() {
            assert!(
                !EN.notes[index + 1..]
                    .iter()
                    .any(|other| other.id == note.id),
                "duplicate note id {}",
                note.id
            );
        }
    }

    #[test]
    fn support_link_only_appears_on_open_source_project_pages() {
        for locale in [EN, SV] {
            let open_source = locale
                .projects
                .iter()
                .filter(|project| project.is_open_source())
                .map(|project| project.slug)
                .collect::<Vec<_>>();
            assert_eq!(open_source, vec!["sketch-mcp-server", "upstream-rust"]);
        }
    }

    #[test]
    fn consulting_routes_through_osolo() {
        for locale in [EN, SV] {
            assert_eq!(locale.consulting.name, "Osolo");
            assert!(locale.consulting.url.starts_with("https://osolo.se"));
            assert!(locale
                .connect_links
                .iter()
                .all(|link| !link.href.contains("osolo.se")));
        }
        assert!(EN.consulting.email.ends_with("@trewhitt.au"));
        assert!(SV.consulting.email.ends_with("@osolo.se"));
    }

    #[test]
    fn contact_does_not_link_to_the_site_itself() {
        for locale in [EN, SV] {
            assert!(locale
                .connect_links
                .iter()
                .all(|link| !link.href.contains("trewhitt")));
        }
    }

    #[test]
    fn bio_content_is_complete() {
        for locale in [EN, SV] {
            assert!(!locale.bio.eyebrow.is_empty());
            assert!(!locale.bio.intro.is_empty());
            assert!(!locale.bio.paragraphs.is_empty());
            assert!(locale.bio.paragraphs.iter().all(|text| !text.is_empty()));
            assert!(!locale.bio.facts.is_empty());
            assert!(!locale.bio.experience.is_empty());
            assert!(!locale.bio.education.is_empty());
            assert!(!locale.bio.earlier_work.is_empty());
            assert!(locale.bio.experience.iter().all(|entry| {
                !entry.period.is_empty()
                    && !entry.role.is_empty()
                    && !entry.company.is_empty()
                    && !entry.summary.is_empty()
            }));
            assert!(locale.bio.education.iter().all(|entry| {
                !entry.period.is_empty() && !entry.school.is_empty() && !entry.programme.is_empty()
            }));
            assert!(locale.bio.experience.iter().any(|entry| entry.current));
        }
    }

    #[test]
    fn section_ids_match_english() {
        assert_eq!(SV.devwp_section.id, EN.devwp_section.id);
        assert_eq!(SV.notes_section.id, EN.notes_section.id);
        assert_eq!(SV.toolbox_section.id, EN.toolbox_section.id);
        assert_eq!(SV.groups_section.id, EN.groups_section.id);
        assert_eq!(SV.projects_section.id, EN.projects_section.id);
        assert_eq!(SV.stack_section.id, EN.stack_section.id);
        assert_eq!(SV.connect_section.id, EN.connect_section.id);
    }
}
