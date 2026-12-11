//! Three-device screenshot gallery for website projects.
//!
//! The triptych shows the same page at desktop, tablet, and mobile widths.
//! Each frame links to the full-size image, which keeps the grid light without
//! adding a lightbox dependency.

use dioxus::prelude::*;

use crate::data::{Locale, Project};
use crate::screenshots::{self, Device, DeviceShot};

#[component]
pub fn DeviceGallery(project: Project) -> Element {
    let locale = use_context::<Locale>();
    let shots = screenshots::for_slug(project.slug);

    rsx! {
        div { class: "mt-8 grid grid-cols-1 gap-10 lg:grid-cols-[6fr_3fr_2fr] lg:items-end lg:gap-6",
            for shot in shots {
                GalleryItem {
                    key: "{shot.device.label(locale.lang)}",
                    project,
                    shot: *shot,
                }
            }
        }
    }
}

#[component]
fn GalleryItem(project: Project, shot: DeviceShot) -> Element {
    let locale = use_context::<Locale>();
    let ui = locale.ui;
    let alt = format!(
        "{}: {} · {} ({})",
        ui.screenshot_label,
        project.title,
        shot.device.label(locale.lang),
        shot.device.viewport()
    );
    let open_label = format!("{}: {}", ui.open_screenshot, alt);
    let figure_class = match shot.device {
        Device::Desktop => "flex min-w-0 flex-col justify-end",
        Device::Tablet => {
            "mx-auto flex w-full max-w-[20rem] min-w-0 flex-col justify-end sm:max-w-[28rem] lg:max-w-none"
        }
        Device::Mobile => {
            "mx-auto flex w-full max-w-[14rem] min-w-0 flex-col justify-end sm:max-w-[18rem] lg:max-w-none"
        }
    };

    rsx! {
        figure { class: "{figure_class}",
            a {
                href: "{shot.src}",
                target: "_blank",
                rel: "noopener noreferrer",
                class: "group block",
                aria_label: "{open_label}",
                DeviceFrame { shot, alt: alt.clone() }
            }
            figcaption { class: "mt-3 flex items-baseline justify-between gap-3 border-t border-hairline pt-2 text-xs text-dim",
                span { "{shot.device.label(locale.lang)}" }
                span { "{shot.device.viewport()}" }
            }
        }
    }
}

#[component]
fn DeviceFrame(shot: DeviceShot, alt: String) -> Element {
    let image_class = "block w-full";
    match shot.device {
        Device::Desktop => rsx! {
            div { class: "flex w-full flex-col items-center",
                div { class: "relative w-full rounded-[0.85rem] border border-[#4a4239]/70 bg-[linear-gradient(145deg,#2f2a24,#171410)] p-[7px] shadow-[0_30px_60px_-28px_rgba(0,0,0,0.95)] transition duration-300 group-hover:-translate-y-0.5 group-hover:border-rust/60",
                    div { class: "relative overflow-hidden rounded-[0.45rem] border border-black/60 bg-panel",
                        div { class: "flex items-center gap-1.5 border-b border-hairline bg-[#1b1815] px-3 py-2",
                            span { class: "h-1.5 w-1.5 rounded-full bg-rust/80" }
                            span { class: "h-1.5 w-1.5 rounded-full bg-amber/60" }
                            span { class: "h-1.5 w-1.5 rounded-full bg-muted/30" }
                            span { class: "ml-2 flex h-4 flex-1 items-center rounded-[2px] border border-hairline/60 bg-void/50 px-2",
                                span { class: "h-1 w-24 rounded-full bg-dim/20" }
                            }
                        }
                        img {
                            src: shot.src,
                            alt,
                            width: shot.width,
                            height: shot.height,
                            loading: "lazy",
                            decoding: "async",
                            class: "{image_class}",
                        }
                        div { class: "pointer-events-none absolute inset-0 bg-[linear-gradient(115deg,rgba(255,255,255,0.07),transparent_35%)]" }
                    }
                    div { class: "flex h-5 items-center justify-center",
                        div { class: "h-1 w-8 rounded-full bg-white/10" }
                    }
                }
                div { class: "h-6 w-16 bg-[linear-gradient(90deg,#1b1815,#2f2a24,#1b1815)]" }
                div { class: "h-1.5 w-40 rounded-full bg-[#2f2a24] shadow-[0_12px_24px_-12px_rgba(0,0,0,0.9)]" }
            }
        },
        Device::Tablet => rsx! {
            div { class: "relative w-full",
                div { class: "absolute -right-[3px] top-[18%] h-12 w-[3px] rounded-r-full bg-[#4a4239]" }
                div { class: "absolute -left-[3px] top-[14%] h-8 w-[3px] rounded-l-full bg-[#3a332b]" }
                div { class: "absolute -left-[3px] top-[24%] h-8 w-[3px] rounded-l-full bg-[#3a332b]" }
                div { class: "relative rounded-[1.6rem] border border-[#4a4239]/70 bg-[linear-gradient(145deg,#2f2a24,#171410)] p-[10px] shadow-[0_28px_55px_-28px_rgba(0,0,0,0.95)] transition duration-300 group-hover:-translate-y-0.5 group-hover:border-rust/60",
                    div { class: "relative overflow-hidden rounded-[1.05rem] border border-black/60 bg-panel",
                        img {
                            src: shot.src,
                            alt,
                            width: shot.width,
                            height: shot.height,
                            loading: "lazy",
                            decoding: "async",
                            class: "{image_class}",
                        }
                        div { class: "pointer-events-none absolute inset-0 bg-[linear-gradient(120deg,rgba(255,255,255,0.07),transparent_32%)]" }
                    }
                    div { class: "absolute left-1/2 top-[4px] h-1.5 w-1.5 -translate-x-1/2 rounded-full bg-black/80 ring-1 ring-white/10" }
                }
            }
        },
        Device::Mobile => rsx! {
            div { class: "relative w-full",
                div { class: "absolute -right-[3px] top-[22%] h-10 w-[3px] rounded-r-full bg-[#4a4239]" }
                div { class: "absolute -left-[3px] top-[16%] h-7 w-[3px] rounded-l-full bg-[#3a332b]" }
                div { class: "absolute -left-[3px] top-[24%] h-7 w-[3px] rounded-l-full bg-[#3a332b]" }
                div { class: "relative rounded-[2.35rem] border border-[#4a4239]/70 bg-[linear-gradient(145deg,#2f2a24,#171410)] p-[9px] shadow-[0_30px_60px_-26px_rgba(0,0,0,0.95)] transition duration-300 group-hover:-translate-y-0.5 group-hover:border-rust/60",
                    div { class: "relative overflow-hidden rounded-[1.85rem] border border-black/60 bg-panel",
                        img {
                            src: shot.src,
                            alt,
                            width: shot.width,
                            height: shot.height,
                            loading: "lazy",
                            decoding: "async",
                            class: "{image_class}",
                        }
                        div { class: "pointer-events-none absolute inset-0 bg-[linear-gradient(120deg,rgba(255,255,255,0.08),transparent_32%)]" }
                        div { class: "pointer-events-none absolute left-1/2 top-[9px] h-[18px] w-[68px] -translate-x-1/2 rounded-full bg-black/90 ring-1 ring-white/10",
                            div { class: "absolute right-2 top-1/2 h-1.5 w-1.5 -translate-y-1/2 rounded-full bg-[#18242b]" }
                        }
                        div { class: "pointer-events-none absolute bottom-[7px] left-1/2 h-1 w-20 -translate-x-1/2 rounded-full bg-white/40" }
                    }
                }
            }
        },
    }
}
