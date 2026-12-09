//! Typed content contract for the SpiZeak portfolio.
//!
//! All copy, links, and structured facts live here so section components stay
//! presentational. Every field is static: no runtime allocation is required to
//! render the page.

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Link {
    pub label: &'static str,
    pub href: &'static str,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct NavLink {
    pub label: &'static str,
    pub href: &'static str,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct SectionCopy {
    pub id: &'static str,
    pub title: &'static str,
    pub intro: &'static str,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Site {
    pub name: &'static str,
    pub handle: &'static str,
    pub role: &'static str,
    pub headline: &'static str,
    pub subheadline: &'static str,
    pub motto: &'static str,
    pub motto_author: &'static str,
    pub footer_note: &'static str,
    pub github_url: &'static str,
    pub website_url: &'static str,
    pub github_cta: &'static str,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct NowItem {
    pub label: &'static str,
    pub value: &'static str,
    pub href: &'static str,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Product {
    pub name: &'static str,
    pub description: &'static str,
    pub migration_note: &'static str,
    pub repo_url: &'static str,
    pub releases_url: &'static str,
    pub release_line: &'static str,
    pub screenshot_alt: &'static str,
    pub screenshot_caption: &'static str,
    pub capabilities: &'static [&'static str],
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Note {
    pub title: &'static str,
    pub body: &'static str,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Group {
    pub name: &'static str,
    pub role: &'static str,
    pub summary: &'static str,
    pub links: &'static [Link],
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ProjectCategory {
    All,
    RustSystems,
    WebTooling,
    OpenSource,
}

impl ProjectCategory {
    pub const FILTERS: &'static [Self] = &[
        Self::All,
        Self::RustSystems,
        Self::WebTooling,
        Self::OpenSource,
    ];

    pub const fn label(self) -> &'static str {
        match self {
            Self::All => "All",
            Self::RustSystems => "Rust & systems",
            Self::WebTooling => "Web & tooling",
            Self::OpenSource => "Open source",
        }
    }

    pub fn matches(self, project: &Project) -> bool {
        self == Self::All || project.categories.contains(&self)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Project {
    pub slug: &'static str,
    pub title: &'static str,
    pub subtitle: &'static str,
    pub status: &'static str,
    pub categories: &'static [ProjectCategory],
    pub summary: &'static str,
    pub tags: &'static [&'static str],
    pub problem: &'static str,
    pub solution: &'static str,
    pub highlights: &'static [&'static str],
    pub links: &'static [Link],
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct StackGroup {
    pub label: &'static str,
    pub items: &'static [&'static str],
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct ConnectLink {
    pub label: &'static str,
    pub href: &'static str,
    pub handle: &'static str,
    pub description: &'static str,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct UiCopy {
    pub skip_to_content: &'static str,
    pub open_menu: &'static str,
    pub close_menu: &'static str,
    pub view_project: &'static str,
    pub close_dialog: &'static str,
    pub problem: &'static str,
    pub solution: &'static str,
    pub highlights: &'static str,
    pub links: &'static str,
    pub filter_label: &'static str,
}

pub const SITE: Site = Site {
    name: "Max Trewhitt",
    handle: "@SpiZeak",
    role: "Founder & Principal Engineer",
    headline: "I build DevWP, a local WordPress manager written in Rust.",
    subheadline: "I'm Max Trewhitt. I also lead engineering at Elezta and build my own tools under the Trewhitt name. Most of my time goes into native tooling, WordPress, and the infrastructure underneath both.",
    motto: "An idiot admires complexity, a genius admires simplicity.",
    motto_author: "Terry A. Davis",
    footer_note: "Max Trewhitt • Built with Dioxus.",
    github_url: "https://github.com/SpiZeak",
    website_url: "https://trewhitt.au",
    github_cta: "GitHub",
};

/// Language metadata for the English build. The Swedish build at
/// `trewhitt.se` mirrors the same page in Swedish.
pub const LANGUAGE: &str = "en-AU";
pub const OG_LOCALE: &str = "en_AU";
pub const ALTERNATE_LANGUAGE: &str = "sv-SE";
pub const ALTERNATE_OG_LOCALE: &str = "sv_SE";
pub const ALTERNATE_URL: &str = "https://trewhitt.se";

pub const NAV_LINKS: &[NavLink] = &[
    NavLink {
        label: "DevWP",
        href: "#devwp",
    },
    NavLink {
        label: "Groups",
        href: "#groups",
    },
    NavLink {
        label: "Work",
        href: "#work",
    },
    NavLink {
        label: "Notes",
        href: "#notes",
    },
    NavLink {
        label: "Contact",
        href: "#contact",
    },
];

pub const HERO_CTAS: &[Link] = &[
    Link {
        label: "See DevWP",
        href: "#devwp",
    },
    Link {
        label: "Read the notes",
        href: "#notes",
    },
];

pub const NOW_ITEMS: &[NowItem] = &[
    NowItem {
        label: "Shipping",
        value: "DevWP v0.15.0, 34 releases",
        href: "https://github.com/SpiZeak/DevWP/releases",
    },
    NowItem {
        label: "Leading",
        value: "Elezta",
        href: "https://elezta.se",
    },
    NowItem {
        label: "Upstream",
        value: "rust-analyzer contributions",
        href: "https://github.com/rust-lang/rust-analyzer",
    },
];

pub const DEVWP_SECTION: SectionCopy = SectionCopy {
    id: "devwp",
    title: "DevWP",
    intro: "A local WordPress manager built in Rust. I started it because local WordPress setups were doing too much by hand.",
};

pub const DEVWP: Product = Product {
    name: "DevWP",
    description: "DevWP is a single Rust binary built with Dioxus. It talks to the Docker Engine API directly, runs a shared FrankenPHP, MariaDB, Redis, and Mailpit stack, and gives every site its own Caddy config, database, and webroot.",
    migration_note: "The first version was a Tauri app with a React and TypeScript renderer. The current version is one Dioxus binary. The React components became RSX, the IPC layer disappeared, and the UI now calls Rust functions directly. The hardest part was moving shared state into process-wide signals so Docker log streams and certificate threads could write to it safely. Packaging moved to cargo-packager, so the release path no longer includes a Node toolchain.",
    repo_url: "https://github.com/SpiZeak/DevWP",
    releases_url: "https://github.com/SpiZeak/DevWP/releases",
    release_line: "v0.15.0 · 34 releases · MIT",
    screenshot_alt: "The DevWP desktop app showing a list of local WordPress sites and service controls.",
    screenshot_caption: "DevWP 0.15.0: site list, service status, and per-site actions.",
    capabilities: &[
        "Single Rust binary with a Dioxus UI",
        "Docker Engine API through Bollard, no Docker CLI",
        "FrankenPHP, MariaDB, Redis, and Mailpit",
        "Per-site Caddy config, database, WP-CLI, and export/import",
        "CLI and GUI from the same binary",
    ],
};

pub const NOTES: &[Note] = &[
    Note {
        title: "Moving DevWP from Tauri to Dioxus",
        body: "The old DevWP was a Tauri backend with a React and TypeScript renderer. The current version is one Rust binary. The React components became Dioxus RSX, the IPC layer disappeared, and the UI calls backend functions directly. The hard part was not the components. It was moving shared state into process-wide signals so Docker log streams and certificate threads could write to it safely. Packaging moved to cargo-packager, so the release path no longer includes a Node toolchain.",
    },
    Note {
        title: "Why DevWP runs one shared stack",
        body: "Each site gets its own Caddy config, database, and webroot, but DevWP does not start a full Compose stack per site. One FrankenPHP container, one MariaDB container, one Redis container, and one Mailpit container run for the whole install. That keeps startup and memory predictable, and it matches how most local WordPress work actually happens. The tradeoff is that a broken shared service affects every site, so the service panel and health checks matter.",
    },
];

pub const NOTES_SECTION: SectionCopy = SectionCopy {
    id: "notes",
    title: "Notes",
    intro: "Short write-ups on decisions I've had to explain more than once.",
};

pub const GROUPS_SECTION: SectionCopy = SectionCopy {
    id: "groups",
    title: "Groups",
    intro: "The names I work under. Elezta is the company, Trewhitt is the name I use for my own creations, and Osolo is the consultancy work.",
};

pub const GROUPS: &[Group] = &[
    Group {
        name: "Elezta",
        role: "Co-Founder & Lead Engineer",
        summary: "Quoting, work orders, supplier catalogs, and Swish/Stripe invoicing for electrical contractors.",
        links: &[
            Link {
                label: "Marketing site",
                href: "https://elezta.se",
            },
            Link {
                label: "SaaS app",
                href: "https://app.elezta.se",
            },
        ],
    },
    Group {
        name: "Trewhitt",
        role: "A grouping name for my creations",
        summary: "The name I use to group my own tools, experiments, writing, and open-source work. English at trewhitt.au and max.trewhitt.au; Swedish at trewhitt.se and max.trewhitt.se.",
        links: &[
            Link {
                label: "English",
                href: "https://trewhitt.au",
            },
            Link {
                label: "Svenska",
                href: "https://trewhitt.se",
            },
        ],
    },
    Group {
        name: "Osolo",
        role: "Senior Web Developer & Consultant",
        summary: "Senior consultancy work on high-traffic WordPress, WooCommerce, membership platforms, and large multisite networks.",
        links: &[],
    },
];

pub const PROJECTS_SECTION: SectionCopy = SectionCopy {
    id: "work",
    title: "Selected work",
    intro: "Open-source and client work outside DevWP. The details include the parts I had to solve, not just the stack.",
};

pub const PROJECTS: &[Project] = &[
    Project {
        slug: "upstream-rust",
        title: "Upstream Rust",
        subtitle: "rust-lang/rust-analyzer contributions",
        status: "Upstream",
        categories: &[ProjectCategory::RustSystems, ProjectCategory::OpenSource],
        summary: "Focused fixes in the Rust language server. I use rust-analyzer every day, so I fix the parts that get in the way.",
        tags: &["Rust", "rust-analyzer", "Developer tooling"],
        problem: "rust-analyzer sits behind nearly every Rust editor. Small gaps in analysis or editor behavior ripple across the whole Rust tooling stack.",
        solution: "I send focused fixes upstream instead of maintaining a private fork. The work targets behavior editors depend on every day.",
        highlights: &[
            "Merged changes in the official rust-analyzer repository",
            "Fixes aimed at everyday editor and tooling behavior",
            "Upstream contribution, not a divergent fork",
        ],
        links: &[Link {
            label: "rust-lang/rust-analyzer",
            href: "https://github.com/rust-lang/rust-analyzer",
        }],
    },
    Project {
        slug: "embedded-rust",
        title: "Embedded Rust & Hardware Systems",
        subtitle: "Bare-metal firmware for Nordic silicon",
        status: "R&D",
        categories: &[ProjectCategory::RustSystems],
        summary: "Bare-metal experiments on Nordic microcontrollers, built with async Rust.",
        tags: &["Embassy", "Ariel OS", "nRF54L15", "nRF52840"],
        problem: "Embedded work usually means a C toolchain, an aging HAL, and a long path from prototype to reliable firmware. Hardware constraints expose every shortcut.",
        solution: "I use async Rust on Embassy and Ariel OS to target Nordic silicon directly. Peripherals, timing, and power behavior stay explicit.",
        highlights: &[
            "Async bare-metal firmware with Embassy",
            "Targets nRF54L15 and nRF52840 microcontrollers",
            "Structured around Ariel OS for low-level hardware work",
        ],
        links: &[Link {
            label: "GitHub profile",
            href: "https://github.com/SpiZeak",
        }],
    },
    Project {
        slug: "enterprise-wordpress",
        title: "Enterprise WordPress & Multisite Tooling",
        subtitle: "Bedrock, Sage, and a 600+ site network",
        status: "Production",
        categories: &[ProjectCategory::WebTooling, ProjectCategory::OpenSource],
        summary: "Bedrock and Sage platforms, including a 600+ site multisite network, plus small utilities for recurring problems.",
        tags: &["Bedrock", "Sage", "Multisite", "WooCommerce"],
        problem: "Enterprise WordPress platforms accumulate sites, plugins, and deployment rituals until maintenance dominates feature work. Multisite networks multiply every structural mistake across hundreds of installs.",
        solution: "I architect with Roots Bedrock and Sage so configuration, dependencies, and themes stay versioned and deployable. Shared utilities absorb recurring problems instead of duplicating fixes across individual sites.",
        highlights: &[
            "600+ site multisite network under one operational model",
            "Bedrock and Sage architectures with versioned configuration",
            "Open-source utilities for recurring platform problems",
        ],
        links: &[Link {
            label: "GitHub profile",
            href: "https://github.com/SpiZeak",
        }],
    },
];

pub const STACK_SECTION: SectionCopy = SectionCopy {
    id: "stack",
    title: "What I actually use",
    intro: "The tools I reach for by default. Not a complete inventory, and not a ranking.",
};

pub const STACK_GROUPS: &[StackGroup] = &[
    StackGroup {
        label: "Daily",
        items: &["Rust", "Dioxus", "Docker", "Linux"],
    },
    StackGroup {
        label: "Web",
        items: &["WordPress", "FrankenPHP", "TypeScript"],
    },
    StackGroup {
        label: "Data",
        items: &["MariaDB", "Redis"],
    },
    StackGroup {
        label: "Hardware",
        items: &["Embassy", "probe-rs"],
    },
];

pub const CONNECT_SECTION: SectionCopy = SectionCopy {
    id: "contact",
    title: "Contact",
    intro:
        "For consulting, collaboration, or a question about DevWP, these are the fastest routes.",
};

pub const CONNECT_LINKS: &[ConnectLink] = &[
    ConnectLink {
        label: "GitHub",
        href: "https://github.com/SpiZeak",
        handle: "@SpiZeak",
        description: "Open-source work, DevWP, and upstream changes.",
    },
    ConnectLink {
        label: "Website",
        href: "https://trewhitt.au",
        handle: "trewhitt.au",
        description: "The English Trewhitt site. Also at max.trewhitt.au.",
    },
    ConnectLink {
        label: "Svenska",
        href: "https://trewhitt.se",
        handle: "trewhitt.se",
        description: "Den svenska versionen. Även på max.trewhitt.se.",
    },
    ConnectLink {
        label: "Elezta",
        href: "https://elezta.se",
        handle: "elezta.se",
        description: "The Elezta marketing site.",
    },
    ConnectLink {
        label: "Elezta App",
        href: "https://app.elezta.se",
        handle: "app.elezta.se",
        description: "The Elezta SaaS application.",
    },
    ConnectLink {
        label: "DevWP",
        href: "https://github.com/SpiZeak/DevWP",
        handle: "SpiZeak/DevWP",
        description: "DevWP repository and releases.",
    },
];

pub const UI: UiCopy = UiCopy {
    skip_to_content: "Skip to content",
    open_menu: "Open menu",
    close_menu: "Close menu",
    view_project: "Open project",
    close_dialog: "Close dialog",
    problem: "The problem",
    solution: "What I did",
    highlights: "Details",
    links: "Links",
    filter_label: "Filter work",
};
