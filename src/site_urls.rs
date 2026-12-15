//! Host-aware canonical and alternate URLs.
//!
//! The English and Swedish sites share one Dioxus bundle. Production uses the
//! public domains. Local development selects the language with a query
//! parameter on one dev-server origin: `?lang=en` or `?lang=se`. The choice is
//! persisted in `localStorage` so it survives navigation and reloads.

use crate::data::{
    Lang, ALTERNATE_DOMAIN, ALTERNATE_LABEL, ALTERNATE_LANGUAGE, ALTERNATE_OG_LOCALE,
    ALTERNATE_URL, LANGUAGE, LANGUAGE_LABEL, OG_LOCALE, SITE, SITE_DOMAIN,
};

/// Storage key used to keep the local development language across navigation.
#[cfg(target_arch = "wasm32")]
const LOCAL_LANGUAGE_KEY: &str = "trewhitt_lang";

/// Canonical and alternate URLs plus the language metadata for this host.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct SiteUrls {
    pub canonical: String,
    pub alternate: String,
    pub origin: String,
    pub lang: Lang,
    pub language: &'static str,
    pub og_locale: &'static str,
    pub alternate_language: &'static str,
    pub alternate_og_locale: &'static str,
    pub alternate_label: &'static str,
}

impl SiteUrls {
    /// Swedish is the primary edition, so it is the `x-default` target for
    /// every page.
    pub fn x_default(&self) -> &str {
        match self.lang {
            Lang::En => &self.alternate,
            Lang::Sv => &self.canonical,
        }
    }
}

/// Resolve URLs for the current browser location.
pub fn resolve() -> SiteUrls {
    match browser_location() {
        Some(location) => location.resolve(&location.pathname),
        None => production(Lang::En, "/"),
    }
}

/// Resolve URLs for a route path with an explicit language. Components use
/// this after `App` has resolved the locale, which avoids re-reading the query
/// or storage before the persistence effect runs.
pub fn resolve_for_lang(path: &str, lang: Lang) -> SiteUrls {
    match browser_location() {
        Some(location) => location.resolve_lang(path, lang),
        None => production(lang, path),
    }
}

/// Persist the local development language in `localStorage`. Production language is
/// derived from the hostname, so this is a no-op there.
#[cfg(target_arch = "wasm32")]
pub fn persist_local_language(lang: Lang) {
    if let Some(location) = browser_location() {
        if is_local(&location.hostname) {
            if let Some(window) = web_sys::window() {
                if let Ok(Some(storage)) = window.local_storage() {
                    let _ = storage.set_item(LOCAL_LANGUAGE_KEY, lang.query_value());
                }
            }
        }
    }
}

/// Persist the local development language in `localStorage`. No-op outside wasm.
#[cfg(not(target_arch = "wasm32"))]
pub fn persist_local_language(_lang: Lang) {}

struct BrowserLocation {
    protocol: String,
    hostname: String,
    port: String,
    pathname: String,
    search: String,
}

impl BrowserLocation {
    fn resolve(&self, path: &str) -> SiteUrls {
        self.resolve_lang(path, self.detected_language())
    }

    fn detected_language(&self) -> Lang {
        if is_local(&self.hostname) {
            self.query_language()
                .or_else(stored_language)
                .unwrap_or(Lang::En)
        } else {
            language_from_host(&self.hostname).unwrap_or(Lang::En)
        }
    }

    fn resolve_lang(&self, path: &str, language: Lang) -> SiteUrls {
        if is_local(&self.hostname) {
            language_site(
                language,
                self.local_url(language, path),
                self.local_url(language.other(), path),
                self.origin_for(&self.hostname),
            )
        } else {
            match language_from_host(&self.hostname) {
                Some(host_language) => production(host_language, path),
                None => production(Lang::En, path),
            }
        }
    }

    fn query_language(&self) -> Option<Lang> {
        self.search.strip_prefix('?')?.split('&').find_map(|pair| {
            let (key, value) = pair.split_once('=')?;
            if key != "lang" {
                return None;
            }
            language_value(value)
        })
    }

    fn local_url(&self, language: Lang, path: &str) -> String {
        let path = normalized_path(path);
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

fn production(language: Lang, path: &str) -> SiteUrls {
    let path = normalized_path(path);
    let (canonical_base, alternate_base) = match language {
        Lang::En => (SITE.website_url, ALTERNATE_URL),
        Lang::Sv => (ALTERNATE_URL, SITE.website_url),
    };
    let canonical = page_url(canonical_base, &path);
    let alternate = page_url(alternate_base, &path);
    language_site(language, canonical, alternate, canonical_base.to_string())
}

fn language_site(language: Lang, canonical: String, alternate: String, origin: String) -> SiteUrls {
    match language {
        Lang::En => SiteUrls {
            canonical,
            alternate,
            origin,
            lang: Lang::En,
            language: LANGUAGE,
            og_locale: OG_LOCALE,
            alternate_language: ALTERNATE_LANGUAGE,
            alternate_og_locale: ALTERNATE_OG_LOCALE,
            alternate_label: ALTERNATE_LABEL,
        },
        Lang::Sv => SiteUrls {
            canonical,
            alternate,
            origin,
            lang: Lang::Sv,
            language: ALTERNATE_LANGUAGE,
            og_locale: ALTERNATE_OG_LOCALE,
            alternate_language: LANGUAGE,
            alternate_og_locale: OG_LOCALE,
            alternate_label: LANGUAGE_LABEL,
        },
    }
}

fn language_value(value: &str) -> Option<Lang> {
    match value {
        "en" => Some(Lang::En),
        "se" | "sv" => Some(Lang::Sv),
        _ => None,
    }
}

/// Normalize a router pathname before it is appended to an origin.
fn normalized_path(path: &str) -> String {
    let path = path.split(['?', '#']).next().unwrap_or("");
    if path.is_empty() {
        "/".to_string()
    } else if path.starts_with('/') {
        path.to_string()
    } else {
        format!("/{path}")
    }
}

/// Keep the domain root canonical without a trailing slash, while preserving
/// a slash for every deeper path.
fn page_url(base: &str, path: &str) -> String {
    if path == "/" {
        base.to_string()
    } else {
        format!("{base}{path}")
    }
}

fn language_from_host(hostname: &str) -> Option<Lang> {
    if domain_prefix(hostname, SITE_DOMAIN).is_some() {
        Some(Lang::En)
    } else if domain_prefix(hostname, ALTERNATE_DOMAIN).is_some() {
        Some(Lang::Sv)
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

#[cfg(target_arch = "wasm32")]
fn stored_language() -> Option<Lang> {
    let storage = web_sys::window()?.local_storage().ok()??;
    let value = storage.get_item(LOCAL_LANGUAGE_KEY).ok()??;
    language_value(&value)
}

#[cfg(not(target_arch = "wasm32"))]
fn stored_language() -> Option<Lang> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn local(hostname: &str, path: &str, search: &str) -> BrowserLocation {
        BrowserLocation {
            protocol: "http:".into(),
            hostname: hostname.into(),
            port: "8080".into(),
            pathname: path.into(),
            search: search.into(),
        }
    }

    #[test]
    fn production_domains_pick_their_language() {
        assert_eq!(language_from_host("trewhitt.au"), Some(Lang::En));
        assert_eq!(language_from_host("max.trewhitt.au"), Some(Lang::En));
        assert_eq!(language_from_host("trewhitt.se"), Some(Lang::Sv));
        assert_eq!(language_from_host("max.trewhitt.se"), Some(Lang::Sv));
        assert_eq!(language_from_host("notreallytrewhitt.au"), None);
    }

    #[test]
    fn local_query_parameter_selects_language() {
        assert_eq!(local("localhost", "/", "").query_language(), None);
        assert_eq!(
            local("localhost", "/", "?lang=en").query_language(),
            Some(Lang::En)
        );
        assert_eq!(
            local("localhost", "/", "?lang=se").query_language(),
            Some(Lang::Sv)
        );
        assert_eq!(
            local("localhost", "/", "?lang=sv").query_language(),
            Some(Lang::Sv)
        );
    }

    #[test]
    fn local_urls_keep_the_current_origin() {
        let english = local("localhost", "/", "?lang=se");
        let urls = english.resolve(&english.pathname);
        assert_eq!(urls.lang, Lang::Sv);
        assert_eq!(urls.language, ALTERNATE_LANGUAGE);
        assert_eq!(urls.canonical, "http://localhost:8080/?lang=se");
        assert_eq!(urls.alternate, "http://localhost:8080/?lang=en");
        assert_eq!(urls.origin, "http://localhost:8080");
        assert_eq!(urls.alternate_label, LANGUAGE_LABEL);
    }

    #[test]
    fn local_urls_keep_the_current_path() {
        let swedish = local("localhost", "/work/spira-botanik", "?lang=se");
        let urls = swedish.resolve(&swedish.pathname);
        assert_eq!(
            urls.canonical,
            "http://localhost:8080/work/spira-botanik?lang=se"
        );
        assert_eq!(
            urls.alternate,
            "http://localhost:8080/work/spira-botanik?lang=en"
        );
        assert_eq!(urls.origin, "http://localhost:8080");
    }

    #[test]
    fn production_urls_keep_the_current_path() {
        let urls = production(Lang::Sv, "/work/spira-botanik");
        assert_eq!(urls.lang, Lang::Sv);
        assert_eq!(urls.canonical, "https://max.trewhitt.se/work/spira-botanik");
        assert_eq!(urls.alternate, "https://max.trewhitt.au/work/spira-botanik");
        assert_eq!(urls.origin, "https://max.trewhitt.se");
    }

    #[test]
    fn x_default_always_points_at_the_swedish_edition() {
        let english = production(Lang::En, "/work/gasjakten");
        assert_eq!(
            english.x_default(),
            "https://max.trewhitt.se/work/gasjakten"
        );

        let swedish = production(Lang::Sv, "/work/gasjakten");
        assert_eq!(
            swedish.x_default(),
            "https://max.trewhitt.se/work/gasjakten"
        );
    }

    #[test]
    fn production_root_has_no_trailing_slash() {
        let urls = production(Lang::En, "/");
        assert_eq!(urls.canonical, "https://max.trewhitt.au");
        assert_eq!(urls.alternate, "https://max.trewhitt.se");
    }

    #[test]
    fn explicit_language_overrides_the_detected_language() {
        let english = local("localhost", "/work/spira-botanik", "?lang=en");
        let urls = english.resolve_lang("/work/spira-botanik", Lang::Sv);
        assert_eq!(urls.lang, Lang::Sv);
        assert_eq!(
            urls.canonical,
            "http://localhost:8080/work/spira-botanik?lang=se"
        );
        assert_eq!(
            urls.alternate,
            "http://localhost:8080/work/spira-botanik?lang=en"
        );
        assert_eq!(urls.alternate_label, LANGUAGE_LABEL);
    }

    #[test]
    fn resolve_for_lang_uses_the_requested_path_off_web() {
        let urls = resolve_for_lang("/work/gasjakten", Lang::Sv);
        assert_eq!(urls.canonical, "https://max.trewhitt.se/work/gasjakten");
        assert_eq!(urls.alternate, "https://max.trewhitt.au/work/gasjakten");
        assert_eq!(urls.alternate_label, LANGUAGE_LABEL);
    }

    #[test]
    fn loopback_defaults_to_english() {
        let urls = local("127.0.0.1", "/", "").resolve("/");
        assert_eq!(urls.lang, Lang::En);
        assert_eq!(urls.language, LANGUAGE);
        assert_eq!(urls.canonical, "http://127.0.0.1:8080/?lang=en");
        assert_eq!(urls.alternate, "http://127.0.0.1:8080/?lang=se");
        assert!(is_local("localhost"));
        assert!(!is_local("trewhitt.se"));
    }

    #[test]
    fn paths_are_normalized_before_building_urls() {
        assert_eq!(normalized_path(""), "/");
        assert_eq!(normalized_path("/"), "/");
        assert_eq!(normalized_path("work/x"), "/work/x");
        assert_eq!(normalized_path("/work/x?lang=se"), "/work/x");
        assert_eq!(normalized_path("/work/x#top"), "/work/x");
    }

    #[test]
    fn language_values_are_shared_by_query_and_cookie() {
        assert_eq!(language_value("en"), Some(Lang::En));
        assert_eq!(language_value("se"), Some(Lang::Sv));
        assert_eq!(language_value("sv"), Some(Lang::Sv));
        assert_eq!(language_value("de"), None);
    }
}
