//! Codebase language coverage per project.
//!
//! Percentages are the share of non-blank source lines in each project's
//! tracked source files. Generated data files, lockfiles, test fixtures, and
//! vendored assets are excluded so a single seeded price list or generated
//! type dump does not dominate the bar. Client themes count only the main
//! theme built for the site. Projects without a local checkout have no entry.

/// One language's share of a codebase.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct LanguageShare {
    /// `None` groups the trailing languages into an "Other" bucket.
    pub language: Option<&'static str>,
    pub percent: u8,
}

impl LanguageShare {
    /// Language name, with the trailing bucket localized.
    pub const fn label(self, lang: crate::data::Lang) -> &'static str {
        match self.language {
            Some(name) => name,
            None => match lang {
                crate::data::Lang::En => "Other",
                crate::data::Lang::Sv => "Övrigt",
            },
        }
    }
}

/// Coverage for one project.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct ProjectLanguages {
    pub slug: &'static str,
    pub shares: &'static [LanguageShare],
}

const fn lang(language: &'static str, percent: u8) -> LanguageShare {
    LanguageShare {
        language: Some(language),
        percent,
    }
}

const fn other(percent: u8) -> LanguageShare {
    LanguageShare {
        language: None,
        percent,
    }
}

/// Measured coverage, ordered by percentage within each project.
pub const PROJECT_LANGUAGES: &[ProjectLanguages] = &[
    ProjectLanguages {
        slug: "devwp",
        shares: &[
            lang("Rust", 94),
            lang("Python", 2),
            lang("CSS", 2),
            lang("Shell", 1),
            other(1),
        ],
    },
    ProjectLanguages {
        slug: "elezta",
        shares: &[lang("TypeScript", 81), lang("SQL", 18), other(1)],
    },
    ProjectLanguages {
        slug: "sketch-mcp-server",
        shares: &[lang("Rust", 100)],
    },
    ProjectLanguages {
        slug: "spira-botanik",
        shares: &[
            lang("HTML", 75),
            lang("CSS", 13),
            lang("Python", 7),
            lang("JavaScript", 3),
            other(2),
        ],
    },
    ProjectLanguages {
        slug: "vaxtquizet",
        shares: &[
            lang("Rust", 91),
            lang("Python", 5),
            lang("CSS", 2),
            lang("JavaScript", 1),
            other(1),
        ],
    },
    ProjectLanguages {
        slug: "gasjakten",
        shares: &[
            lang("Rust", 44),
            lang("JavaScript", 25),
            lang("HTML", 12),
            lang("TypeScript", 12),
            other(7),
        ],
    },
    ProjectLanguages {
        slug: "maxade-prints",
        shares: &[lang("Rust", 78), lang("CSS", 21), lang("Dockerfile", 1)],
    },
    ProjectLanguages {
        slug: "gyllene-koppen",
        shares: &[lang("HTML", 56), lang("CSS", 44)],
    },
    ProjectLanguages {
        slug: "fagelskyddsgruppen",
        shares: &[lang("PHP", 60), lang("SCSS", 33), lang("JavaScript", 7)],
    },
    ProjectLanguages {
        slug: "sveriges-tamfagelforening",
        shares: &[
            lang("SCSS", 50),
            lang("PHP", 36),
            lang("JavaScript", 13),
            lang("CSS", 1),
        ],
    },
    ProjectLanguages {
        slug: "ninjatay",
        shares: &[
            lang("PHP", 80),
            lang("SCSS", 11),
            lang("CSS", 4),
            lang("HTML", 4),
            lang("JavaScript", 1),
        ],
    },
    ProjectLanguages {
        slug: "embedded-rust",
        shares: &[
            lang("Rust", 89),
            lang("TypeScript", 5),
            lang("HTML", 3),
            lang("CSS", 2),
            other(1),
        ],
    },
    ProjectLanguages {
        slug: "upstream-rust",
        shares: &[lang("Rust", 100)],
    },
];

/// Coverage shares for a project slug, if the codebase was measured.
pub fn for_slug(slug: &str) -> Option<&'static [LanguageShare]> {
    PROJECT_LANGUAGES
        .iter()
        .find(|entry| entry.slug == slug)
        .map(|entry| entry.shares)
}

/// Bar colour. Rust keeps the site accent, TypeScript and JavaScript share a
/// second warm tone, and the rest use a neutral ramp so the bar reads as
/// hierarchy rather than a rainbow.
pub fn color(share: LanguageShare) -> &'static str {
    match share.language {
        Some("Rust") => "#d97745",
        Some("TypeScript") | Some("JavaScript") => "#e6a36f",
        Some("HTML") => "#b6aa9c",
        Some("PHP") => "#9a8c7d",
        Some("SCSS") => "#7d766d",
        Some("CSS") => "#8d8174",
        Some("Python") => "#a89a86",
        Some("SQL") => "#6f6459",
        Some("Shell") => "#5f564d",
        Some("Dockerfile") => "#5c544b",
        _ => "#4a423b",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::EN;

    #[test]
    fn coverage_matches_known_projects_and_sums_to_100() {
        for entry in PROJECT_LANGUAGES {
            assert!(
                EN.projects.iter().any(|project| project.slug == entry.slug)
                    || EN.devwp_project.slug == entry.slug,
                "coverage for unknown project {}",
                entry.slug
            );
            assert!(!entry.shares.is_empty(), "{}", entry.slug);
            let total: u16 = entry.shares.iter().map(|share| share.percent as u16).sum();
            assert_eq!(total, 100, "{}", entry.slug);
            assert!(entry.shares.iter().all(|share| share.percent > 0));
            assert!(
                entry
                    .shares
                    .iter()
                    .take(entry.shares.len().saturating_sub(1))
                    .all(|share| share.language.is_some()),
                "{} puts Other outside the last slot",
                entry.slug
            );
        }
    }

    #[test]
    fn coverage_slugs_are_unique() {
        for (index, entry) in PROJECT_LANGUAGES.iter().enumerate() {
            assert!(
                !PROJECT_LANGUAGES[index + 1..]
                    .iter()
                    .any(|other| other.slug == entry.slug),
                "duplicate coverage slug {}",
                entry.slug
            );
        }
    }
}
