//! Brand marks for work items.
//!
//! Only projects with an owned mark are listed here. Conceptual case studies
//! and projects without a real logo keep their typographic fallback. The same
//! asset is used for both languages.

use dioxus::prelude::*;

pub const DEVWP: Asset = asset!("/assets/images/logos/devwp.png");
const SKETCH_MCP_SERVER: Asset = asset!("/assets/images/logos/sketch-mcp-server.svg");
const ELEZTA: Asset = asset!("/assets/images/logos/elezta.svg");
const SPIRA_BOTANIK: Asset = asset!("/assets/images/logos/spira-botanik.svg");
const VAXT_QUIZET: Asset = asset!("/assets/images/logos/vaxtquizet.png");
const GASJAKTEN: Asset = asset!("/assets/images/logos/gasjakten.png");
const MAXADE_PRINTS: Asset = asset!("/assets/images/logos/maxade-prints.svg");
const FAGELSKYDDSGRUPPEN: Asset = asset!("/assets/images/logos/fagelskyddsgruppen.webp");
const SVERIGES_TAMFAGELFORENING: Asset =
    asset!("/assets/images/logos/sveriges-tamfagelforening.webp");
const NINJATAY: Asset = asset!("/assets/images/logos/ninjatay.jpg");
const OSOLO: Asset = asset!("/assets/images/logos/osolo.svg");
const LIGHTWEB: Asset = asset!("/assets/images/logos/lightweb.png");
const VINNOVERA: Asset = asset!("/assets/images/logos/vinnovera.png");
const KYH: Asset = asset!("/assets/images/logos/kyh.svg");
const CYBERGYMNASIET: Asset = asset!("/assets/images/logos/cybergymnasiet.svg");

/// Brand mark for a project slug. Projects without an owned mark return `None`.
pub fn for_project(slug: &str) -> Option<Asset> {
    match slug {
        "devwp" => Some(DEVWP),
        "sketch-mcp-server" => Some(SKETCH_MCP_SERVER),
        "elezta" => Some(ELEZTA),
        "spira-botanik" => Some(SPIRA_BOTANIK),
        "vaxtquizet" => Some(VAXT_QUIZET),
        "gasjakten" => Some(GASJAKTEN),
        "maxade-prints" => Some(MAXADE_PRINTS),
        "fagelskyddsgruppen" => Some(FAGELSKYDDSGRUPPEN),
        "sveriges-tamfagelforening" => Some(SVERIGES_TAMFAGELFORENING),
        "ninjatay" => Some(NINJATAY),
        _ => None,
    }
}

/// Brand mark for a venture name.
pub fn for_group(name: &str) -> Option<Asset> {
    match name {
        "Elezta" => Some(ELEZTA),
        "Osolo" => Some(OSOLO),
        _ => None,
    }
}

/// Brand mark for an employer or school. Unlisted names fall back to a
/// typographic monogram in the experience timeline.
pub fn for_company(name: &str) -> Option<Asset> {
    match name {
        "Elezta" => Some(ELEZTA),
        "Osolo" | "Osolo Consultant Group AB" => Some(OSOLO),
        "Lightweb AB" => Some(LIGHTWEB),
        "Vinnovera" | "Robotkodarn / Vinnovera" => Some(VINNOVERA),
        "KYH" => Some(KYH),
        "Cybergymnasiet" => Some(CYBERGYMNASIET),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn live_sites_have_logos() {
        for slug in [
            "devwp",
            "sketch-mcp-server",
            "elezta",
            "spira-botanik",
            "vaxtquizet",
            "gasjakten",
            "maxade-prints",
            "fagelskyddsgruppen",
            "sveriges-tamfagelforening",
            "ninjatay",
        ] {
            assert!(for_project(slug).is_some(), "{slug}");
        }
    }

    #[test]
    fn conceptual_projects_have_no_logo() {
        for slug in [
            "upstream-rust",
            "embedded-rust",
            "enterprise-wordpress",
            "gyllene-koppen",
        ] {
            assert!(for_project(slug).is_none(), "{slug}");
        }
    }

    #[test]
    fn ventures_have_logos() {
        assert!(for_group("Elezta").is_some());
        assert!(for_group("Osolo").is_some());
        assert!(for_group("Unknown").is_none());
    }

    #[test]
    fn companies_have_logos_and_others_fall_back() {
        assert!(for_company("Elezta").is_some());
        assert!(for_company("Osolo Consultant Group AB").is_some());
        assert!(for_company("Lightweb AB").is_some());
        assert!(for_company("Robotkodarn / Vinnovera").is_some());
        assert!(for_company("KYH").is_some());
        assert!(for_company("Cybergymnasiet").is_some());
        assert!(for_company("Unknown AB").is_none());
    }
}
