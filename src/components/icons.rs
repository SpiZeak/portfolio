//! Inline stroke icon set. Icons inherit `currentColor`, are hidden from
//! assistive technology, and render at a fixed square size.

use dioxus::prelude::*;

/// Stable icon identifiers shared across the app.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum IconName {
    Github,
    ArrowUpRight,
    ArrowLeft,
    ArrowRight,
    Menu,
    Close,
    Check,
}

/// Renders a single inline SVG icon.
#[component]
pub fn Icon(
    name: IconName,
    #[props(default = 24)] size: u32,
    #[props(default)] class: String,
) -> Element {
    rsx! {
        svg {
            class: "shrink-0 {class}",
            xmlns: "http://www.w3.org/2000/svg",
            view_box: "0 0 24 24",
            width: "{size}",
            height: "{size}",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "1.75",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            "aria-hidden": "true",
            "focusable": "false",
            {glyph(name)}
        }
    }
}

fn glyph(name: IconName) -> Element {
    match name {
        IconName::Github => rsx! {
            path { d: "M15 22v-4a4.8 4.8 0 0 0-1-3.5c3 0 6-2 6-5.5.08-1.25-.27-2.48-1-3.5.28-1.15.28-2.35 0-3.5 0 0-1 0-3 1.5-2.64-.5-5.36-.5-8 0C6 2 5 2 5 2c-.3 1.15-.3 2.35 0 3.5A5.4 5.4 0 0 0 4 9c0 3.5 3 5.5 6 5.5-.39.49-.68 1.05-.85 1.65-.17.6-.22 1.23-.15 1.85v4" }
            path { d: "M9 18c-4.51 2-5-2-7-2" }
        },
        IconName::ArrowUpRight => rsx! {
            path { d: "M7 17 17 7" }
            path { d: "M7 7h10v10" }
        },
        IconName::ArrowLeft => rsx! {
            path { d: "M19 12H5" }
            path { d: "m12 19-7-7 7-7" }
        },
        IconName::ArrowRight => rsx! {
            path { d: "M5 12h14" }
            path { d: "m12 5 7 7-7 7" }
        },
        IconName::Menu => rsx! {
            path { d: "M4 6h16" }
            path { d: "M4 12h16" }
            path { d: "M4 18h16" }
        },
        IconName::Close => rsx! {
            path { d: "M18 6 6 18" }
            path { d: "m6 6 12 12" }
        },
        IconName::Check => rsx! {
            path { d: "M20 6 9 17l-5-5" }
        },
    }
}
