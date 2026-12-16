//! Sketch MCP Server case study: the Sketch document to MCP server to AI tool
//! flow, the tool families, and the client install command.

use dioxus::prelude::*;

use super::icons::{Icon, IconName};
use crate::data::{Lang, Locale};

const RENDER: Asset = asset!("/assets/images/work/sketch-mcp-server/artboard.webp");

/// Architecture and workflow band for the Sketch MCP Server case study.
#[component]
pub fn SketchMcpCaseStudy() -> Element {
    let locale = use_context::<Locale>();
    let (
        heading,
        intro,
        steps,
        tools_heading,
        tools,
        terminal_name,
        commands,
        terminal_note,
        render_heading,
        render_body,
        render_alt,
    ) = match locale.lang {
        Lang::En => (
            "System shape",
            "One binary between a Sketch document and the AI tool, with the tools grouped by what the agent needs next.",
            [
                (
                    "design.sketch",
                    "Sketch document",
                    "Zip archive of JSON: artboards, frames, symbols, styles",
                ),
                (
                    "sketch-mcp-server",
                    "Rust MCP server",
                    "20 tools over stdio or Streamable HTTP",
                ),
                (
                    "AI tools",
                    "Claude, ChatGPT, editors",
                    "Structure, CSS, tokens, and rendered PNGs",
                ),
            ],
            "Tool families",
            [
                (
                    "Overview",
                    "Summary, pages, document structure, node search",
                ),
                (
                    "Details",
                    "Frames, fills, borders, text runs, symbols, variants",
                ),
                (
                    "Tokens",
                    "Colour variables, shared styles, CSS custom properties",
                ),
                (
                    "Implementation",
                    "getNodeCss stacks and fills, getComponentSpec per variant",
                ),
                (
                    "Render",
                    "PNG or SVG with a size cap, scale, and warnings",
                ),
            ],
            "sketch-mcp-server",
            [
                "claude mcp add -s user sketch -- sketch-mcp-server",
                "sketch-mcp-server --http localhost:3000",
            ],
            "Prebuilt binaries for macOS, Linux, and Windows. MIT licensed.",
            "Rendered output",
            "A 750 x 1624 artboard from the test fixture, returned by renderNodeAsBase64 as a 724 x 1568 PNG at scale 0.966, with text, symbols, and embedded images.",
            "A Sketch artboard from the test fixture rendered to PNG by the MCP server, showing a driver document review form with status icons.",
        ),
        Lang::Sv => (
            "Systemets form",
            "En binär mellan ett Sketch-dokument och AI-verktyget, med verktygen grupperade efter vad agenten behöver härnäst.",
            [
                (
                    "design.sketch",
                    "Sketch-dokument",
                    "Zip-arkiv med JSON: artboards, frames, symboler, stilar",
                ),
                (
                    "sketch-mcp-server",
                    "MCP-server i Rust",
                    "20 verktyg över stdio eller Streamable HTTP",
                ),
                (
                    "AI-verktyg",
                    "Claude, ChatGPT, redigerare",
                    "Struktur, CSS, tokens och renderade PNG:er",
                ),
            ],
            "Verktygsfamiljer",
            [
                (
                    "Översikt",
                    "Sammanfattning, sidor, dokumentstruktur, nodesökning",
                ),
                (
                    "Detaljer",
                    "Frames, fyllningar, ramar, textruns, symboler, varianter",
                ),
                (
                    "Tokens",
                    "Färgvariabler, delade stilar, CSS-anpassade egenskaper",
                ),
                (
                    "Implementering",
                    "getNodeCss för stackar och fyllningar, getComponentSpec per variant",
                ),
                (
                    "Rendering",
                    "PNG eller SVG med storleksgräns, skala och varningar",
                ),
            ],
            "sketch-mcp-server",
            [
                "claude mcp add -s user sketch -- sketch-mcp-server",
                "sketch-mcp-server --http localhost:3000",
            ],
            "Förbyggda binärer för macOS, Linux och Windows. MIT-licens.",
            "Renderad utdata",
            "En artboard på 750 x 1624 från testfixturen, returnerad av renderNodeAsBase64 som en PNG på 724 x 1568 i skala 0.966, med text, symboler och inbäddade bilder.",
            "En Sketch-artboard från testfixturen renderad till PNG av MCP-servern, med ett formulär för granskning av förardokument och statusikoner.",
        ),
    };

    rsx! {
        section {
            class: "mt-14 border-t border-hairline pt-10",
            aria_labelledby: "sketch-mcp-architecture-title",
            h2 {
                id: "sketch-mcp-architecture-title",
                class: "scroll-mt-28 font-display text-3xl leading-tight text-ink",
                "{heading}"
            }
            p { class: "mt-2 max-w-2xl text-sm leading-relaxed text-muted", "{intro}" }

            div { class: "mt-8 border border-hairline bg-panel/50 p-4 sm:p-6",
                div { class: "grid gap-3 sm:grid-cols-[1fr_auto_1fr_auto_1fr] sm:items-center",
                    for (index, (title, label, detail)) in steps.into_iter().enumerate() {
                        Fragment { key: "step-{index}",
                            if index > 0 {
                                div {
                                    class: "hidden items-center justify-center text-dim sm:flex",
                                    aria_hidden: "true",
                                    Icon { name: IconName::ArrowRight, size: 16 }
                                }
                            }
                            div { class: "border border-hairline bg-void/60 p-4",
                                p { class: "font-mono text-sm text-ink", "{title}" }
                                p { class: "mt-1 text-sm text-muted", "{label}" }
                                p { class: "mt-2 text-xs leading-relaxed text-dim", "{detail}" }
                            }
                        }
                    }
                }

                div { class: "mt-8 border-t border-hairline pt-6",
                    p { class: "text-xs uppercase tracking-[0.18em] text-dim", "{tools_heading}" }
                    div { class: "mt-3 grid gap-3 sm:grid-cols-2 lg:grid-cols-5",
                        for (title, detail) in tools {
                            div { key: "{title}", class: "border border-hairline/70 bg-void/50 p-3",
                                p { class: "text-sm text-ink", "{title}" }
                                p { class: "mt-1 text-xs leading-relaxed text-dim", "{detail}" }
                            }
                        }
                    }
                }

                div { class: "mt-8 grid gap-6 border-t border-hairline pt-6 sm:grid-cols-[auto_1fr] sm:items-center",
                    div { class: "flex justify-center",
                        img {
                            src: RENDER,
                            alt: "{render_alt}",
                            width: 724,
                            height: 1568,
                            loading: "lazy",
                            decoding: "async",
                            class: "h-[360px] w-auto border border-hairline bg-void/60 object-contain sm:h-[420px]",
                        }
                    }
                    div {
                        p { class: "text-xs uppercase tracking-[0.18em] text-dim", "{render_heading}" }
                        p { class: "mt-2 max-w-md text-sm leading-relaxed text-muted", "{render_body}" }
                    }
                }

                div { class: "mt-8 border border-hairline bg-void/60",
                    div { class: "flex items-center gap-3 border-b border-hairline px-4 py-3",
                        div { class: "flex items-center gap-1.5", aria_hidden: "true",
                            span { class: "h-2 w-2 rounded-full bg-hairline" }
                            span { class: "h-2 w-2 rounded-full bg-hairline" }
                            span { class: "h-2 w-2 rounded-full bg-rust" }
                        }
                        span { class: "ml-auto font-mono text-[0.7rem] text-dim", "{terminal_name}" }
                    }
                    pre { class: "overflow-x-auto whitespace-pre-wrap break-words p-4 font-mono text-xs leading-[1.9] text-muted sm:p-5",
                        code {
                            for command in commands {
                                span { key: "{command}", class: "block",
                                    span { class: "text-rust", "$ " }
                                    "{command}"
                                }
                            }
                        }
                    }
                    div { class: "border-t border-hairline px-4 py-3 font-mono text-[0.7rem] text-dim",
                        "{terminal_note}"
                    }
                }
            }
        }
    }
}
