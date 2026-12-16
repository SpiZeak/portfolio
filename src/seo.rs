//! SEO helpers: description truncation and JSON-LD builders.
//!
//! The site is bilingual and host-aware. Every builder takes the locale and the
//! current origin so the generated entities point at the canonical domain.

use serde_json::json;

use crate::data::{Lang, Locale, Note, Project, Technology};

/// Google truncates descriptions at roughly 155 characters.
pub const DESCRIPTION_LIMIT: usize = 155;
/// Stable social image served from `public/`.
pub const DEFAULT_OG_IMAGE: &str = "/og-default.png";
pub const OG_IMAGE_WIDTH: u32 = 1200;
pub const OG_IMAGE_HEIGHT: u32 = 630;
/// Stable portrait used by the Person entity.
pub const PERSON_IMAGE: &str = "/avatar-640.avif";
/// One entity id across both domains so search engines see one person.
pub const PERSON_ID: &str = "https://max.trewhitt.au/#person";
/// Elezta organization entity, referenced by the Person affiliation.
pub const ELEZTA_ID: &str = "https://elezta.se/#organization";

/// Collapse whitespace and cut at a word boundary.
pub fn describe(input: &str) -> String {
    let normalized = input.split_whitespace().collect::<Vec<_>>().join(" ");
    if normalized.chars().count() <= DESCRIPTION_LIMIT {
        return normalized;
    }

    let mut out = String::new();
    for word in normalized.split(' ') {
        let next_len = out.chars().count() + usize::from(!out.is_empty()) + word.chars().count();
        if next_len > DESCRIPTION_LIMIT.saturating_sub(1) {
            break;
        }
        if !out.is_empty() {
            out.push(' ');
        }
        out.push_str(word);
    }
    out.push('…');
    out
}

/// MIME type for an Open Graph image path.
pub fn image_mime(path: &str) -> &'static str {
    match path.rsplit('.').next().unwrap_or("") {
        "avif" => "image/avif",
        "webp" => "image/webp",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "svg" => "image/svg+xml",
        _ => "image/png",
    }
}

/// BCP 47 tag used by JSON-LD.
pub const fn language_tag(lang: Lang) -> &'static str {
    match lang {
        Lang::En => "en-AU",
        Lang::Sv => "sv-SE",
    }
}

/// Person and WebSite entities shared by every page.
pub fn site_graph(locale: &Locale, origin: &str) -> String {
    let site = locale.site;
    let occupation = match locale.lang {
        Lang::En => "Full-stack web developer",
        Lang::Sv => "Fullstack-webbutvecklare",
    };
    let person = json!({
        "@type": "Person",
        "@id": PERSON_ID,
        "name": site.name,
        "alternateName": site.handle,
        "jobTitle": site.role,
        "description": site.subheadline,
        "url": origin,
        "image": format!("{origin}{PERSON_IMAGE}"),
        "sameAs": [site.github_url, site.kofi_url],
        "worksFor": {
            "@type": "Organization",
            "name": "Osolo Consultant Group AB",
            "url": "https://osolo.se"
        },
        "affiliation": {
            "@id": ELEZTA_ID
        },
        "alumniOf": [
            { "@type": "EducationalOrganization", "name": "KYH" },
            { "@type": "EducationalOrganization", "name": "Cybergymnasiet" }
        ],
        "hasOccupation": {
            "@type": "Occupation",
            "name": occupation
        },
        "knowsAbout": [
            "Rust", "Dioxus", "WordPress", "WooCommerce",
            "Docker", "TypeScript", "SQLite", "Linux", "Supabase"
        ],
        "knowsLanguage": ["en", "sv"],
        "address": {
            "@type": "PostalAddress",
            "addressCountry": "SE"
        },
        "areaServed": {
            "@type": "Country",
            "name": "Sweden"
        }
    });
    let website = json!({
        "@type": "WebSite",
        "@id": format!("{origin}/#website"),
        "url": origin,
        "name": site.name,
        "inLanguage": language_tag(locale.lang),
        "publisher": { "@id": PERSON_ID }
    });
    let elezta = json!({
        "@type": "Organization",
        "@id": ELEZTA_ID,
        "name": "Elezta",
        "url": "https://elezta.se",
        "founder": { "@id": PERSON_ID }
    });

    json!({
        "@context": "https://schema.org",
        "@graph": [person, website, elezta]
    })
    .to_string()
}

/// BreadcrumbList for a page. Returns `None` for the home page and unknown paths.
pub fn breadcrumbs_json(
    locale: &Locale,
    path: &str,
    page_label: &str,
    origin: &str,
) -> Option<String> {
    if path == "/" || path.is_empty() {
        return None;
    }

    let mut items = vec![(locale.ui.home.to_string(), origin.to_string())];
    match path {
        "/work" => items.push((
            locale.projects_section.title.to_string(),
            format!("{origin}/work"),
        )),
        "/notes" => items.push((
            locale.notes_section.title.to_string(),
            format!("{origin}/notes"),
        )),
        "/ventures" => items.push((
            locale.groups_section.title.to_string(),
            format!("{origin}/ventures"),
        )),
        "/about" => items.push((locale.bio.eyebrow.to_string(), format!("{origin}/about"))),
        "/contact" => items.push((
            locale.connect_section.title.to_string(),
            format!("{origin}/contact"),
        )),
        _ if path.starts_with("/work/") => {
            items.push((
                locale.projects_section.title.to_string(),
                format!("{origin}/work"),
            ));
            items.push((page_label.to_string(), format!("{origin}{path}")));
        }
        _ if path.starts_with("/notes/") => {
            items.push((
                locale.notes_section.title.to_string(),
                format!("{origin}/notes"),
            ));
            items.push((page_label.to_string(), format!("{origin}{path}")));
        }
        _ if path.starts_with("/stack/") => {
            items.push((
                locale.toolbox_section.title.to_string(),
                format!("{origin}/notes"),
            ));
            items.push((page_label.to_string(), format!("{origin}{path}")));
        }
        _ => return None,
    }

    let list = items
        .into_iter()
        .enumerate()
        .map(|(index, (name, url))| {
            json!({
                "@type": "ListItem",
                "position": index + 1,
                "name": name,
                "item": url
            })
        })
        .collect::<Vec<_>>();

    Some(
        json!({
            "@context": "https://schema.org",
            "@type": "BreadcrumbList",
            "itemListElement": list
        })
        .to_string(),
    )
}

/// BlogPosting entity for a note.
pub fn blog_posting_json(locale: &Locale, note: &Note, origin: &str) -> String {
    let url = format!("{origin}/notes/{}", note.id);
    json!({
        "@context": "https://schema.org",
        "@type": "BlogPosting",
        "headline": note.title,
        "description": note.summary,
        "datePublished": note.published,
        "dateModified": note.updated,
        "url": url,
        "mainEntityOfPage": { "@id": url },
        "image": format!("{origin}{DEFAULT_OG_IMAGE}"),
        "inLanguage": language_tag(locale.lang),
        "author": { "@id": PERSON_ID },
        "publisher": { "@id": PERSON_ID },
        "isPartOf": { "@id": format!("{origin}/#website") }
    })
    .to_string()
}

/// CreativeWork entity for a project case study.
pub fn creative_work_json(locale: &Locale, project: &Project, origin: &str) -> String {
    let url = format!("{origin}/work/{}", project.slug);
    json!({
        "@context": "https://schema.org",
        "@type": "CreativeWork",
        "name": project.title,
        "description": project.summary,
        "url": url,
        "mainEntityOfPage": { "@id": url },
        "image": format!("{origin}{DEFAULT_OG_IMAGE}"),
        "inLanguage": language_tag(locale.lang),
        "creator": { "@id": PERSON_ID },
        "about": project.tags,
        "isPartOf": { "@id": format!("{origin}/#website") }
    })
    .to_string()
}

/// TechArticle entity for a technology deep dive.
pub fn tech_article_json(locale: &Locale, technology: &Technology, origin: &str) -> String {
    let url = format!("{origin}/stack/{}", technology.slug);
    json!({
        "@context": "https://schema.org",
        "@type": "TechArticle",
        "headline": technology.name,
        "description": technology.tagline,
        "url": url,
        "mainEntityOfPage": { "@id": url },
        "image": format!("{origin}{DEFAULT_OG_IMAGE}"),
        "inLanguage": language_tag(locale.lang),
        "author": { "@id": PERSON_ID },
        "publisher": { "@id": PERSON_ID },
        "about": technology.name,
        "proficiencyLevel": "Expert",
        "isPartOf": { "@id": format!("{origin}/#website") }
    })
    .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn descriptions_keep_short_text() {
        assert_eq!(describe("Short text."), "Short text.");
    }

    #[test]
    fn descriptions_trim_at_word_boundary() {
        let long = "word ".repeat(80);
        let result = describe(&long);
        assert!(result.chars().count() <= DESCRIPTION_LIMIT);
        assert!(result.ends_with('…'));
        assert!(!result.contains("… "));
    }

    #[test]
    fn image_types_follow_the_extension() {
        assert_eq!(image_mime("/a/b.webp"), "image/webp");
        assert_eq!(image_mime("/a/b.avif"), "image/avif");
        assert_eq!(image_mime("/a/b"), "image/png");
    }

    #[test]
    fn person_graph_uses_current_employment_and_education() {
        let graph = site_graph(&crate::data::EN, "https://max.trewhitt.au");
        let value: serde_json::Value = serde_json::from_str(&graph).unwrap();
        let person = &value["@graph"][0];

        assert_eq!(person["worksFor"]["name"], "Osolo Consultant Group AB");
        assert!(person["founder"].is_null());
        assert_eq!(person["affiliation"]["@id"], ELEZTA_ID);
        let elezta = value["@graph"]
            .as_array()
            .unwrap()
            .iter()
            .find(|node| node["name"] == "Elezta")
            .unwrap();
        assert_eq!(elezta["@type"], "Organization");
        assert_eq!(elezta["founder"]["@id"], PERSON_ID);
        assert_eq!(person["alumniOf"][0]["name"], "KYH");
        assert_eq!(person["alumniOf"][1]["name"], "Cybergymnasiet");
        assert_eq!(person["hasOccupation"]["name"], "Full-stack web developer");
    }
}
