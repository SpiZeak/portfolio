//! Header language link with a full-screen handoff.
//!
//! The click is intercepted so the destination can warm up while a splash
//! covers the page. The destination document owns the matching curtain in
//! `index.html`, which lifts once the app has mounted, so the two halves read
//! as a single transition even though the navigation is cross-document.
//!
//! The splash is created directly in the DOM rather than in the virtual DOM:
//! it must be removable on a `pageshow` restore from the back/forward cache,
//! where a component-owned overlay would otherwise come back frozen.

use dioxus::prelude::*;

use super::icons::{Icon, IconName};

/// Minimum time the splash stays up. The destination is prefetched in
/// parallel, so this is the shortest the transition can feel, not a wait.
const MIN_DWELL_MS: u32 = 1000;

/// Session key the arrival curtain reads for a same-origin (local dev)
/// handoff. Cross-origin production navigations use the referrer instead,
/// because `sessionStorage` does not cross origins.
const HANDOFF_KEY: &str = "trewhitt-lang-handoff";

#[component]
pub fn LanguageLink(url: String, label: String, language: String, icon: IconName) -> Element {
    let target = url.clone();
    let target_language = language.clone();

    let onclick = move |event: Event<MouseData>| {
        // Let modified clicks (new tab/window) keep the browser default.
        let modifiers = event.modifiers();
        if modifiers.ctrl() || modifiers.meta() || modifiers.shift() || modifiers.alt() {
            return;
        }
        event.prevent_default();

        if prefers_reduced_motion() {
            navigate_now(&target);
        } else {
            handoff(&target, &target_language);
        }
    };

    rsx! {
        a {
            href: "{url}",
            hreflang: "{language}",
            lang: "{language}",
            class: "lang-link nav-link flex items-center gap-1.5 text-sm text-muted transition-colors duration-150 hover:text-ink",
            onclick,
            Icon { name: icon, size: 20, class: "lang-flag" }
            "{label}"
        }
    }
}

/// Cover the page, warm the destination, then navigate. The fetch is
/// best-effort: it opens the connection and lets the browser cache the
/// document, while the timer guarantees the reader never gets stuck.
fn handoff(url: &str, language: &str) {
    let variant = if language.starts_with("sv") {
        "sv"
    } else {
        "en"
    };
    let script = format!(
        r#"
        (() => {{
            if (document.querySelector(".lang-splash")) return;
            const url = {url:?};
            try {{ sessionStorage.setItem("{HANDOFF_KEY}", String(Date.now())); }} catch (_) {{}}
            try {{
                fetch(url, {{ mode: "no-cors", credentials: "include", priority: "high" }})
                    .catch(() => {{}});
            }} catch (_) {{}}

            const link = document.querySelector(".lang-link");
            const splash = document.createElement("div");
            splash.className = "lang-splash";
            splash.dataset.lang = {variant:?};
            splash.setAttribute("role", "status");
            splash.setAttribute("aria-live", "polite");

            const content = document.createElement("div");
            content.className = "lang-splash__content";

            const flag = link && link.querySelector("svg.lang-flag");
            if (flag) {{
                const clone = flag.cloneNode(true);
                clone.classList.add("lang-splash__flag");
                content.append(clone);
            }}
            const label = document.createElement("p");
            label.className = "lang-splash__label";
            label.textContent = link ? link.textContent.trim() : "";
            content.append(label);

            const rule = document.createElement("span");
            rule.className = "lang-splash__rule";
            rule.setAttribute("aria-hidden", "true");
            content.append(rule);

            splash.append(content);
            document.body.append(splash);

            window.setTimeout(() => window.location.assign(url), {MIN_DWELL_MS});
        }})();
        "#
    );
    let _ = document::eval(&script);
}

#[cfg(target_arch = "wasm32")]
fn prefers_reduced_motion() -> bool {
    web_sys::window()
        .and_then(|window| {
            window
                .match_media("(prefers-reduced-motion: reduce)")
                .ok()
                .flatten()
        })
        .is_some_and(|query| query.matches())
}

#[cfg(not(target_arch = "wasm32"))]
fn prefers_reduced_motion() -> bool {
    false
}

#[cfg(target_arch = "wasm32")]
fn navigate_now(url: &str) {
    if let Some(window) = web_sys::window() {
        let _ = window.location().set_href(url);
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn navigate_now(_url: &str) {}
