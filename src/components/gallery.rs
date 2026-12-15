//! Three-device screenshot gallery for website projects.
//!
//! The triptych shows the same page at desktop, tablet, and mobile widths.
//! Clicking a frame opens a native dialog gallery with device switching and
//! keyboard navigation. The frame remains a link to the full-size image as a
//! no-JavaScript fallback.

use dioxus::prelude::*;

use super::icons::{Icon, IconName};
use crate::data::{Locale, Project};
use crate::screenshots::{self, Device, DeviceShot};

const LIGHTBOX_ID: &str = "screenshot-lightbox";

#[component]
pub fn DeviceGallery(project: Project) -> Element {
    let locale = use_context::<Locale>();
    let shots = screenshots::for_slug(project.slug);
    let mut open = use_signal(|| None::<usize>);

    rsx! {
        div { class: "mt-8 grid grid-cols-1 gap-10 lg:grid-cols-[6fr_3fr_2fr] lg:items-end lg:gap-6",
            for (index, shot) in shots.iter().enumerate() {
                GalleryItem {
                    key: "{shot.device.label(locale.lang)}",
                    project,
                    shot: *shot,
                    priority: index == 0 && shot.device == Device::Desktop,
                    on_open: move |_| open.set(Some(index)),
                }
            }
        }

        ScreenshotLightbox {
            project,
            shots: shots.to_vec(),
            open,
        }
    }
}

#[component]
fn GalleryItem(
    project: Project,
    shot: DeviceShot,
    #[props(default)] priority: bool,
    on_open: EventHandler<()>,
) -> Element {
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
    let frame_id = format!("screenshot-{}-{}", project.slug, shot.device.key());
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
                id: "{frame_id}",
                href: "{shot.src}",
                target: "_blank",
                rel: "noopener noreferrer",
                class: "group block",
                aria_label: "{open_label}",
                onclick: move |event| {
                    event.prevent_default();
                    on_open.call(());
                },
                DeviceFrame { shot, alt: alt.clone(), priority }
            }
            figcaption { class: "mt-3 flex items-baseline justify-between gap-3 border-t border-hairline pt-2 text-xs text-dim",
                span { "{shot.device.label(locale.lang)}" }
                span { "{shot.device.viewport()}" }
            }
        }
    }
}

/// Native dialog viewer shared by the three device frames. Keeping the dialog
/// mounted and calling `showModal` / `close` lets the browser handle the focus
/// trap and restore focus to the frame that opened it.
#[component]
fn ScreenshotLightbox(
    project: Project,
    shots: Vec<DeviceShot>,
    mut open: Signal<Option<usize>>,
) -> Element {
    let locale = use_context::<Locale>();
    let ui = locale.ui;
    let count = shots.len();
    let mut active = use_signal(|| open().unwrap_or(0));
    let mut trigger = use_signal(String::new);
    let current = active();
    let shot = shots[current];
    let previous = (current + count - 1) % count;
    let next = (current + 1) % count;
    let alt = format!(
        "{}: {} · {} ({})",
        ui.screenshot_label,
        project.title,
        shot.device.label(locale.lang),
        shot.device.viewport()
    );
    let shots_for_effect = shots.clone();

    use_effect(move || {
        let script = match open() {
            Some(index) => {
                active.set(index);
                trigger.set(format!(
                    "screenshot-{}-{}",
                    project.slug,
                    shots_for_effect[index].device.key()
                ));
                format!(
                    "const d = document.getElementById('{LIGHTBOX_ID}'); if (d && !d.open) d.showModal();"
                )
            }
            None => {
                let target = trigger.peek().clone();
                let restore = if target.is_empty() {
                    String::new()
                } else {
                    format!("document.getElementById('{target}')?.focus();")
                };
                format!(
                    "const d = document.getElementById('{LIGHTBOX_ID}'); \
                     if (d && d.open) d.close(); {restore}"
                )
            }
        };
        let _ = document::eval(&script);
    });

    rsx! {
        dialog {
            id: LIGHTBOX_ID,
            class: "lightbox",
            aria_labelledby: "screenshot-lightbox-title",
            oncancel: move |event| {
                event.prevent_default();
                open.set(None);
            },
            onkeydown: move |event| {
                if event.key() == Key::Named(NamedKey::ArrowLeft) {
                    event.prevent_default();
                    active.set(previous);
                } else if event.key() == Key::Named(NamedKey::ArrowRight) {
                    event.prevent_default();
                    active.set(next);
                }
            },
            onclick: move |_| open.set(None),

            div {
                class: "relative flex max-h-[100dvh] w-full max-w-6xl flex-col justify-center overflow-y-auto p-4 sm:p-6",
                onclick: move |event| event.stop_propagation(),

                h2 { id: "screenshot-lightbox-title", class: "sr-only",
                    "{ui.screenshots_heading}: {project.title}"
                }

                div { class: "flex items-center justify-between gap-4",
                    p { class: "text-xs tracking-wide text-dim", aria_live: "polite",
                        "{current + 1} / {count}"
                    }
                    button {
                        r#type: "button",
                        class: "grid h-11 w-11 place-items-center border border-hairline text-muted transition duration-150 hover:border-rust hover:text-ink",
                        aria_label: ui.close_screenshot,
                        onclick: move |_| open.set(None),
                        Icon { name: IconName::Close, size: 20 }
                    }
                }

                div { class: "relative mt-4 flex min-h-0 items-center justify-center",
                    if count > 1 {
                        button {
                            r#type: "button",
                            class: "absolute left-0 z-10 grid h-11 w-11 place-items-center border border-hairline bg-void/80 text-muted backdrop-blur transition duration-150 hover:border-rust hover:text-ink",
                            aria_label: ui.previous_project_screenshot,
                            onclick: move |_| active.set(previous),
                            Icon { name: IconName::ArrowLeft, size: 20 }
                        }
                    }
                    img {
                        key: "{current}",
                        src: shot.src,
                        alt,
                        width: shot.width,
                        height: shot.height,
                        loading: "lazy",
                        decoding: "async",
                        class: "media-swap max-h-[66dvh] w-auto max-w-full border border-hairline bg-panel object-contain sm:max-h-[72dvh]",
                    }
                    if count > 1 {
                        button {
                            r#type: "button",
                            class: "absolute right-0 z-10 grid h-11 w-11 place-items-center border border-hairline bg-void/80 text-muted backdrop-blur transition duration-150 hover:border-rust hover:text-ink",
                            aria_label: ui.next_project_screenshot,
                            onclick: move |_| active.set(next),
                            Icon { name: IconName::ArrowRight, size: 20 }
                        }
                    }
                }

                div { class: "mt-4 flex flex-col items-center gap-4 sm:flex-row sm:justify-between",
                    p { class: "text-xs leading-relaxed text-dim",
                        "{shot.device.label(locale.lang)} · {shot.device.viewport()}"
                    }
                    div {
                        class: "flex flex-wrap items-center justify-center gap-2",
                        role: "group",
                        aria_label: ui.screenshots_heading,
                        for (index, candidate) in shots.iter().enumerate() {
                            button {
                                key: "{candidate.device.label(locale.lang)}",
                                r#type: "button",
                                aria_pressed: if index == current { "true" } else { "false" },
                                class: if index == current {
                                    "border border-rust bg-rust/10 px-3 py-2 text-xs text-ink"
                                } else {
                                    "border border-hairline px-3 py-2 text-xs text-muted transition duration-150 hover:border-rust hover:text-ink"
                                },
                                onclick: move |_| active.set(index),
                                "{candidate.device.label(locale.lang)}"
                            }
                        }
                    }
                    a {
                        href: "{shot.src}",
                        target: "_blank",
                        rel: "noopener noreferrer",
                        class: "text-xs text-muted transition-colors duration-150 hover:text-ink",
                        "{ui.open_screenshot}"
                        span { class: "sr-only", " ({ui.opens_in_new_tab})" }
                    }
                }
            }
        }
    }
}

#[component]
fn DeviceFrame(shot: DeviceShot, alt: String, #[props(default)] priority: bool) -> Element {
    let image_class = "block w-full";
    let loading = if priority { "eager" } else { "lazy" };
    let fetchpriority = if priority { "high" } else { "auto" };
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
                            loading: loading,
                            fetchpriority: fetchpriority,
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
                            loading: loading,
                            fetchpriority: fetchpriority,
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
                            loading: loading,
                            fetchpriority: fetchpriority,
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
