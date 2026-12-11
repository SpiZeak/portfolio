//! Elezta system shape: three surfaces, one Supabase backend, and provider
//! calls behind edge functions.

use dioxus::prelude::*;

use crate::data::{Lang, Locale};

/// Architecture summary rendered on the Elezta case study.
#[component]
pub fn EleztaArchitecture() -> Element {
    let locale = use_context::<Locale>();
    let (heading, intro, surfaces, backend, integrations, data_label) = match locale.lang {
        Lang::En => (
            "System shape",
            "Three surfaces, one Supabase backend, and every provider call behind an edge function.",
            [
                ("elezta.se", "Marketing site", "Cloudflare Pages"),
                ("app.elezta.se", "App", "React 19 SPA"),
                ("admin", "Admin", "React Router SPA"),
            ],
            [
                ("Postgres", "One schema, row-level security"),
                ("Auth", "Shared users and sessions"),
                ("Storage", "Drawings and documents"),
                ("Edge functions", "Fortnox, Stripe, and MCP"),
            ],
            [
                ("Fortnox", "OAuth and accounting"),
                ("Stripe", "Seats and add-ons"),
                ("MCP", "ChatGPT and Claude"),
            ],
            "Shared data",
        ),
        Lang::Sv => (
            "Systemets form",
            "Tre ytor, en Supabase-backend och varje leverantörsanrop bakom en edge-funktion.",
            [
                ("elezta.se", "Marknadssajt", "Cloudflare Pages"),
                ("app.elezta.se", "App", "React 19-SPA"),
                ("admin", "Admin", "React Router-SPA"),
            ],
            [
                ("Postgres", "Ett schema, radnivåsäkerhet"),
                ("Auth", "Delade användare och sessioner"),
                ("Storage", "Ritningar och dokument"),
                ("Edge-funktioner", "Fortnox, Stripe och MCP"),
            ],
            [
                ("Fortnox", "OAuth och bokföring"),
                ("Stripe", "Platser och tillägg"),
                ("MCP", "ChatGPT och Claude"),
            ],
            "Delad data",
        ),
    };

    rsx! {
        section {
            class: "mt-14 border-t border-hairline pt-10",
            aria_labelledby: "architecture-title",
            h2 {
                id: "architecture-title",
                class: "scroll-mt-28 font-display text-3xl leading-tight text-ink",
                "{heading}"
            }
            p { class: "mt-2 max-w-2xl text-sm leading-relaxed text-muted", "{intro}" }

            div { class: "mt-8 border border-hairline bg-panel/50 p-4 sm:p-6",
                div { class: "grid gap-3 sm:grid-cols-3",
                    for (title, label, detail) in surfaces {
                        div { key: "{title}", class: "border border-hairline bg-void/60 p-4",
                            p { class: "font-mono text-sm text-ink", "{title}" }
                            p { class: "mt-1 text-sm text-muted", "{label}" }
                            p { class: "mt-2 text-xs text-dim", "{detail}" }
                        }
                    }
                }

                Connector { label: data_label.to_string() }

                div { class: "border border-rust/35 bg-void p-4 sm:p-5",
                    div { class: "flex flex-wrap items-baseline justify-between gap-2",
                        p { class: "font-display text-xl text-ink", "Supabase" }
                        p { class: "text-xs text-dim", "Postgres · Auth · Storage" }
                    }
                    div { class: "mt-4 grid gap-2 sm:grid-cols-2 lg:grid-cols-4",
                        for (title, detail) in backend {
                            div { key: "{title}", class: "border border-hairline/70 bg-panel/40 p-3",
                                p { class: "text-sm text-ink", "{title}" }
                                p { class: "mt-1 text-xs leading-relaxed text-dim", "{detail}" }
                            }
                        }
                    }
                }

                Connector {
                    label: if locale.lang == Lang::En {
                        "Provider calls".to_string()
                    } else {
                        "Leverantörsanrop".to_string()
                    },
                }

                div { class: "grid gap-3 sm:grid-cols-3",
                    for (title, detail) in integrations {
                        div { key: "{title}", class: "border border-hairline bg-void/60 p-4",
                            p { class: "text-sm text-ink", "{title}" }
                            p { class: "mt-1 text-xs leading-relaxed text-dim", "{detail}" }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn Connector(label: String) -> Element {
    rsx! {
        div { class: "flex items-center justify-center gap-3 py-4 text-[10px] uppercase tracking-[0.14em] text-dim",
            span { class: "h-px w-8 bg-hairline" }
            span { "{label}" }
            span { class: "h-px w-8 bg-hairline" }
        }
    }
}
