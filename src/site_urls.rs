//! Host-aware canonical and alternate URLs.
//!
//! The English and Swedish sites share one Dioxus bundle. Production uses the
//! public domains. Local development selects the language with a query
//! parameter on one dev-server origin: `?lang=en` or `?lang=se`.

use crate::data::{
    ALTERNATE_DOMAIN, ALTERNATE_LABEL, ALTERNATE_LANGUAGE, ALTERNATE_OG_LOCALE, ALTERNATE_URL,
    LANGUAGE, LANGUAGE_LABEL, OG_LOCALE, SITE, SITE_DOMAIN,
};

/// Which side of the language pair the current host represents.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Language {
    English,
    Swedish,
}

impl Language {
    const fn other(self) -> Self {
        match self {
            Self::English => Self::Swedish,
            Self::Swedish => Self::English,
        }
    }

    const fn query_value(self) -> &'static str {
        match self {
            Self::English => "en",
            Self::Swedish => "se",
        }
    }
}

/// Canonical and alternate URLs plus the language metadata for this host.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct SiteUrls {
    pub canonical: String,
    pub alternate: String,
    pub language: &'static str,
    pub og_locale: &'static str,
    pub alternate_language: &'static str,
    pub alternate_og_locale: &'static str,
    pub alternate_label: &'static str,
}

/// Resolve URLs from the browser location, falling back to the English
/// production site on non-web targets.
pub fn resolve() -> SiteUrls {
    match browser_location() {
        Some(location) => location.resolve(),
        None => production(Language::English),
    }
}

struct BrowserLocation {
    protocol: String,
    hostname: String,
    port: String,
    pathname: String,
    search: String,
}

impl BrowserLocation {
    fn resolve(&self) -> SiteUrls {
        if is_local(&self.hostname) {
            let language = self.query_language().unwrap_or(Language::English);
            language_site(
                language,
                self.local_url(language),
                self.local_url(language.other()),
            )
        } else {
            match language_from_host(&self.hostname) {
                Some(language) => production(language),
                None => production(Language::English),
            }
        }
    }

    fn query_language(&self) -> Option<Language> {
        self.search.strip_prefix('?')?.split('&').find_map(|pair| {
            let (key, value) = pair.split_once('=')?;
            if key != "lang" {
                return None;
            }
            match value {
                "en" => Some(Language::English),
                "se" | "sv" => Some(Language::Swedish),
                _ => None,
            }
        })
    }

    fn local_url(&self, language: Language) -> String {
        let path = if self.pathname.is_empty() {
            "/"
        } else {
            self.pathname.as_str()
        };
        format!(
            "{}{path}?lang={}",
            self.origin_for(&self.hostname),
            language.query_value()
        )
    }

    fn origin_for(&self, hostname: &str) -> String {
        if self.port.is_empty() {
            format!("{}//{hostname}", self.protocol)
        } else {
            format!("{}//{hostname}:{}", self.protocol, self.port)
        }
    }
}

fn production(language: Language) -> SiteUrls {
    let (canonical, alternate) = match language {
        Language::English => (SITE.website_url.to_string(), ALTERNATE_URL.to_string()),
        Language::Swedish => (ALTERNATE_URL.to_string(), SITE.website_url.to_string()),
    };
    language_site(language, canonical, alternate)
}

fn language_site(language: Language, canonical: String, alternate: String) -> SiteUrls {
    match language {
        Language::English => SiteUrls {
            canonical,
            alternate,
            language: LANGUAGE,
            og_locale: OG_LOCALE,
            alternate_language: ALTERNATE_LANGUAGE,
            alternate_og_locale: ALTERNATE_OG_LOCALE,
            alternate_label: ALTERNATE_LABEL,
        },
        Language::Swedish => SiteUrls {
            canonical,
            alternate,
            language: ALTERNATE_LANGUAGE,
            og_locale: ALTERNATE_OG_LOCALE,
            alternate_language: LANGUAGE,
            alternate_og_locale: OG_LOCALE,
            alternate_label: LANGUAGE_LABEL,
        },
    }
}

fn language_from_host(hostname: &str) -> Option<Language> {
    if domain_prefix(hostname, SITE_DOMAIN).is_some() {
        Some(Language::English)
    } else if domain_prefix(hostname, ALTERNATE_DOMAIN).is_some() {
        Some(Language::Swedish)
    } else {
        None
    }
}

fn domain_prefix<'a>(hostname: &'a str, domain: &str) -> Option<&'a str> {
    let prefix = hostname.strip_suffix(domain)?;
    (prefix.is_empty() || prefix.ends_with('.')).then_some(prefix)
}

fn is_local(hostname: &str) -> bool {
    is_loopback(hostname) || hostname.ends_with(".localhost") || hostname.ends_with(".test")
}

fn is_loopback(hostname: &str) -> bool {
    matches!(hostname, "localhost" | "127.0.0.1" | "::1" | "[::1]")
}

#[cfg(target_arch = "wasm32")]
fn browser_location() -> Option<BrowserLocation> {
    let location = web_sys::window()?.location();
    Some(BrowserLocation {
        protocol: location.protocol().ok()?,
        hostname: location.hostname().ok()?,
        port: location.port().ok()?,
        pathname: location.pathname().ok()?,
        search: location.search().ok()?,
    })
}

#[cfg(not(target_arch = "wasm32"))]
fn browser_location() -> Option<BrowserLocation> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn local(hostname: &str, search: &str) -> BrowserLocation {
        BrowserLocation {
            protocol: "http:".into(),
            hostname: hostname.into(),
            port: "8080".into(),
            pathname: "/".into(),
            search: search.into(),
        }
    }

    #[test]
    fn production_domains_pick_their_language() {
        assert_eq!(language_from_host("trewhitt.au"), Some(Language::English));
        assert_eq!(
            language_from_host("max.trewhitt.au"),
            Some(Language::English)
        );
        assert_eq!(language_from_host("trewhitt.se"), Some(Language::Swedish));
        assert_eq!(
            language_from_host("max.trewhitt.se"),
            Some(Language::Swedish)
        );
        assert_eq!(language_from_host("notreallytrewhitt.au"), None);
    }

    #[test]
    fn local_query_parameter_selects_language() {
        assert_eq!(local("localhost", "").query_language(), None);
        assert_eq!(
            local("localhost", "?lang=en").query_language(),
            Some(Language::English)
        );
        assert_eq!(
            local("localhost", "?lang=se").query_language(),
            Some(Language::Swedish)
        );
        assert_eq!(
            local("localhost", "?lang=sv").query_language(),
            Some(Language::Swedish)
        );
    }

    #[test]
    fn local_urls_keep_the_current_origin() {
        let english = local("localhost", "?lang=se");
        let urls = english.resolve();
        assert_eq!(urls.language, ALTERNATE_LANGUAGE);
        assert_eq!(urls.canonical, "http://localhost:8080/?lang=se");
        assert_eq!(urls.alternate, "http://localhost:8080/?lang=en");
        assert_eq!(urls.alternate_label, LANGUAGE_LABEL);
    }

    #[test]
    fn loopback_defaults_to_english() {
        let urls = local("127.0.0.1", "").resolve();
        assert_eq!(urls.language, LANGUAGE);
        assert_eq!(urls.canonical, "http://127.0.0.1:8080/?lang=en");
        assert_eq!(urls.alternate, "http://127.0.0.1:8080/?lang=se");
        assert!(is_local("localhost"));
        assert!(!is_local("trewhitt.se"));
    }
}
