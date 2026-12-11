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
    Coffee,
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
        IconName::Coffee => rsx! {
            path { d: "M17 8h1a4 4 0 0 1 0 8h-1" }
            path { d: "M3 8h14v9a4 4 0 0 1-4 4H7a4 4 0 0 1-4-4Z" }
            path { d: "M6 2v2" }
            path { d: "M10 2v2" }
            path { d: "M14 2v2" }
        },
        IconName::FlagSweden => rsx! {
            rect {
                class: "flag-se-field",
                x: "1",
                y: "5",
                width: "22",
                height: "14",
                rx: "1.5",
                stroke_width: "1.5"
            }
            path {
                class: "flag-se-cross",
                d: "M7.88 5v14",
                stroke_width: "2.75",
                stroke_linecap: "butt"
            }
            path {
                class: "flag-se-cross",
                d: "M1 12h22",
                stroke_width: "2.8",
                stroke_linecap: "butt"
            }
        },
        IconName::FlagAustralia => rsx! {
            rect {
                class: "flag-au-field",
                x: "1",
                y: "5",
                width: "22",
                height: "14",
                rx: "1.5",
                stroke_width: "1.5"
            }
            path {
                class: "flag-au-jack-white",
                d: "M1 5 12 12M12 5 1 12",
                stroke_width: "1.4",
                stroke_linecap: "butt"
            }
            path {
                class: "flag-au-jack-red",
                d: "M1 5 12 12M12 5 1 12",
                stroke_width: "0.65",
                stroke_linecap: "butt"
            }
            path {
                class: "flag-au-jack-white",
                d: "M6.5 5v7M1 8.5h11",
                stroke_width: "2.3",
                stroke_linecap: "butt"
            }
            path {
                class: "flag-au-jack-red",
                d: "M6.5 5v7M1 8.5h11",
                stroke_width: "1.1",
                stroke_linecap: "butt"
            }
            path {
                class: "flag-au-star",
                d: "M6.5 13.8 6.83 14.81 7.83 14.44 7.25 15.33 8.16 15.88 7.1 15.98 7.24 17.03 6.5 16.27 5.76 17.03 5.9 15.98 4.84 15.88 5.75 15.33 5.17 14.44 6.17 14.81Z",
                fill: "currentColor",
                stroke: "none"
            }
            path {
                class: "flag-au-star",
                d: "M17.5 14.81 17.74 15.55 18.48 15.28 18.05 15.93 18.72 16.34 17.94 16.41 18.04 17.19 17.5 16.62 16.96 17.19 17.06 16.41 16.28 16.34 16.95 15.93 16.52 15.28 17.26 15.55Z",
                fill: "currentColor",
                stroke: "none"
            }
            path {
                class: "flag-au-star",
                d: "M14.64 11.45 14.88 12.19 15.62 11.92 15.19 12.57 15.86 12.98 15.08 13.05 15.18 13.83 14.64 13.26 14.1 13.83 14.2 13.05 13.42 12.98 14.09 12.57 13.66 11.92 14.4 12.19Z",
                fill: "currentColor",
                stroke: "none"
            }
            path {
                class: "flag-au-star",
                d: "M17.5 6.41 17.74 7.15 18.48 6.88 18.05 7.53 18.72 7.94 17.94 8.01 18.04 8.79 17.5 8.22 16.96 8.79 17.06 8.01 16.28 7.94 16.95 7.53 16.52 6.88 17.26 7.15Z",
                fill: "currentColor",
                stroke: "none"
            }
            path {
                class: "flag-au-star",
                d: "M20.36 9.91 20.6 10.65 21.34 10.38 20.91 11.03 21.58 11.44 20.8 11.51 20.9 12.29 20.36 11.72 19.82 12.29 19.92 11.51 19.14 11.44 19.81 11.03 19.38 10.38 20.12 10.65Z",
                fill: "currentColor",
                stroke: "none"
            }
            path {
                class: "flag-au-star",
                d: "M18.38 13.2 18.54 13.59 18.97 13.63 18.65 13.91 18.74 14.32 18.38 14.1 18.02 14.32 18.11 13.91 17.79 13.63 18.22 13.59Z",
                fill: "currentColor",
                stroke: "none"
            }
        },
    }
}
