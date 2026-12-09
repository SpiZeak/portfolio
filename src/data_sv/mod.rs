//! Swedish content, served at `trewhitt.se`.
//!
//! This module mirrors the shape of [`crate::data`]. The typed structs and the
//! content contract live in `data.rs`; here we only supply Swedish copies of
//! every string so the same components can render either language.

pub mod content;
pub mod projects;

use crate::data::{Lang, Locale};

/// Swedish content, served at `trewhitt.se`.
pub const SV: Locale = Locale {
    lang: Lang::Sv,
    site: &content::SITE,
    nav_links: content::NAV_LINKS,
    hero_ctas: content::HERO_CTAS,
    devwp_section: &content::DEVWP_SECTION,
    devwp: &content::DEVWP,
    notes: content::NOTES,
    notes_section: &content::NOTES_SECTION,
    groups_section: &content::GROUPS_SECTION,
    groups: content::GROUPS,
    projects_section: &projects::PROJECTS_SECTION,
    projects: projects::PROJECTS,
    stack_section: &content::STACK_SECTION,
    stack_groups: content::STACK_GROUPS,
    connect_section: &content::CONNECT_SECTION,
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
        assert_eq!(SV.site.website_url, "https://trewhitt.se");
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
        assert_eq!(SV.projects.len(), EN.projects.len());
        assert_eq!(SV.devwp.capabilities.len(), EN.devwp.capabilities.len());
        assert_eq!(SV.devwp.screenshots.len(), EN.devwp.screenshots.len());
    }

    #[test]
    fn swedish_projects_keep_english_slugs_and_links() {
        for (sv, en) in SV.projects.iter().zip(EN.projects.iter()) {
            assert_eq!(sv.slug, en.slug);
            assert_eq!(sv.categories, en.categories);
            assert_eq!(sv.links.len(), en.links.len());
            for (sv_link, en_link) in sv.links.iter().zip(en.links.iter()) {
                assert_eq!(sv_link.href, en_link.href);
            }
        }
    }

    #[test]
    fn section_ids_match_english() {
        assert_eq!(SV.devwp_section.id, EN.devwp_section.id);
        assert_eq!(SV.notes_section.id, EN.notes_section.id);
        assert_eq!(SV.groups_section.id, EN.groups_section.id);
        assert_eq!(SV.projects_section.id, EN.projects_section.id);
        assert_eq!(SV.stack_section.id, EN.stack_section.id);
        assert_eq!(SV.connect_section.id, EN.connect_section.id);
    }
}
