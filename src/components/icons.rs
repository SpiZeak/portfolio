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
    Mail,
    Phone,
    FlagSweden,
    FlagAustralia,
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
        IconName::Mail => rsx! {
            rect { x: "2", y: "4", width: "20", height: "16", rx: "2" }
            path { d: "m22 7-8.97 5.7a1.94 1.94 0 0 1-2.06 0L2 7" }
        },
        IconName::Phone => rsx! {
            path { d: "M22 16.92v3a2 2 0 0 1-2.18 2 19.79 19.79 0 0 1-8.63-3.07 19.5 19.5 0 0 1-6-6 19.79 19.79 0 0 1-3.07-8.67A2 2 0 0 1 4.11 2h3a2 2 0 0 1 2 1.72 12.84 12.84 0 0 0 .7 2.81 2 2 0 0 1-.45 2.11L8.09 9.91a16 16 0 0 0 6 6l1.27-1.27a2 2 0 0 1 2.11-.45 12.84 12.84 0 0 0 2.81.7A2 2 0 0 1 22 16.92z" }
        },
        IconName::FlagSweden => rsx! {
            rect { x: "1", y: "5", width: "22", height: "14", rx: "1.5" }
            path {
                d: "M7.8 5.5v13",
                stroke_width: "3",
                stroke_linecap: "butt"
            }
            path {
                d: "M1.5 12h21",
                stroke_width: "3",
                stroke_linecap: "butt"
            }
        },
        IconName::FlagAustralia => rsx! {
            rect { x: "1", y: "5", width: "22", height: "14", rx: "1.5" }
            path { d: "M12 5v7H1" }
            path { d: "M1 5l11 7M12 5 1 12" }
            path { d: "M6.5 5v7M1 8.5h11" }
            path {
                d: "M6.5 14l.38 1.17 1.23.01-.99.73.37 1.18-1-.73-1 .73.37-1.18-.99-.73 1.23-.01Z",
                fill: "currentColor",
                stroke: "none"
            }
            circle { cx: "17.5", cy: "9.5", r: "0.85", fill: "currentColor", stroke: "none" }
            circle { cx: "15", cy: "12", r: "0.75", fill: "currentColor", stroke: "none" }
            circle { cx: "20", cy: "12", r: "0.75", fill: "currentColor", stroke: "none" }
            circle { cx: "17.5", cy: "14.5", r: "0.75", fill: "currentColor", stroke: "none" }
            circle { cx: "17", cy: "11.7", r: "0.45", fill: "currentColor", stroke: "none" }
        },
    }
}
