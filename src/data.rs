//! Typed content contract for the SpiZeak portfolio.
//!
//! All copy, links, and structured facts live here so section components stay
//! presentational. Every field is static: no runtime allocation is required to
//! render the page.

/// The language a page is rendered in. Drives both content selection and
/// document metadata.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lang {
    En,
    Sv,
}

impl Lang {
    pub const fn other(self) -> Self {
        match self {
            Self::En => Self::Sv,
            Self::Sv => Self::En,
        }
    }

    pub const fn query_value(self) -> &'static str {
        match self {
            Self::En => "en",
            Self::Sv => "se",
        }
    }
}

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
    pub kofi_url: &'static str,
    pub website_url: &'static str,
    pub github_cta: &'static str,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Product {
    pub name: &'static str,
    pub description: &'static str,
    pub migration_note: &'static str,
    pub repo_url: &'static str,
    pub releases_url: &'static str,
    pub release_line: &'static str,
    pub screenshots: &'static [Screenshot],
    pub capabilities: &'static [&'static str],
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Template {
    pub id: &'static str,
    pub name: &'static str,
    pub eyebrow: &'static str,
    pub title: &'static str,
    pub description: &'static str,
    pub repo_url: &'static str,
    pub repo_cta: &'static str,
    pub quick_start: &'static [&'static str],
    pub terminal_note: &'static str,
    pub meta: &'static str,
    pub built_with_label: &'static str,
    pub built_with: &'static [Link],
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Screenshot {
    pub alt: &'static str,
    pub caption: &'static str,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Note {
    pub id: &'static str,
    pub title: &'static str,
    pub summary: &'static str,
    pub published: &'static str,
    pub updated: &'static str,
    pub body: &'static str,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct GroupFact {
    pub label: &'static str,
    pub value: &'static str,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Group {
    pub name: &'static str,
    pub role: &'static str,
    pub summary: &'static str,
    pub description: &'static str,
    pub facts: &'static [GroupFact],
    pub focus: &'static [&'static str],
    pub related: &'static [Link],
    pub links: &'static [Link],
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct TechnologySection {
    pub title: &'static str,
    pub body: &'static str,
    pub points: &'static [&'static str],
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Technology {
    pub slug: &'static str,
    pub name: &'static str,
    pub monogram: &'static str,
    pub eyebrow: &'static str,
    pub tagline: &'static str,
    pub intro: &'static str,
    pub facts: &'static [GroupFact],
    pub sections: &'static [TechnologySection],
    pub related: &'static [Link],
    pub links: &'static [Link],
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ProjectCategory {
    All,
    RustSystems,
    WebTooling,
    Sites,
    ClientWork,
    OpenSource,
}

impl ProjectCategory {
    pub const FILTERS: &'static [Self] = &[
        Self::All,
        Self::RustSystems,
        Self::WebTooling,
        Self::Sites,
        Self::ClientWork,
        Self::OpenSource,
    ];

    pub const fn label(self, lang: Lang) -> &'static str {
        match lang {
            Lang::En => match self {
                Self::All => "All",
                Self::RustSystems => "Rust & systems",
                Self::WebTooling => "Web & tooling",
                Self::Sites => "Live sites",
                Self::ClientWork => "Client work",
                Self::OpenSource => "Open source",
            },
            Lang::Sv => match self {
                Self::All => "Alla",
                Self::RustSystems => "Rust & system",
                Self::WebTooling => "Webb & verktyg",
                Self::Sites => "Aktiva sajter",
                Self::ClientWork => "Kundarbete",
                Self::OpenSource => "Öppen källkod",
            },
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
    pub role: &'static str,
    pub period: &'static str,
    pub team: &'static str,
    pub result: &'static str,
    pub related_notes: &'static [&'static str],
    pub categories: &'static [ProjectCategory],
    pub summary: &'static str,
    pub tags: &'static [&'static str],
    pub problem: &'static str,
    pub solution: &'static str,
    pub highlights: &'static [&'static str],
    pub links: &'static [Link],
}

impl Project {
    /// True for case studies about open-source work that is not also client
    /// work. Those pages offer one quiet way to support the work.
    pub fn is_open_source(&self) -> bool {
        self.categories.contains(&ProjectCategory::OpenSource)
            && !self.categories.contains(&ProjectCategory::ClientWork)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct StackGroup {
    pub label: &'static str,
    pub description: &'static str,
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
pub struct Consulting {
    pub name: &'static str,
    pub role: &'static str,
    pub url: &'static str,
    pub email: &'static str,
    pub phone: &'static str,
    pub phone_href: &'static str,
    pub summary: &'static str,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct BioFact {
    pub label: &'static str,
    pub value: &'static str,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Experience {
    pub period: &'static str,
    pub role: &'static str,
    pub company: &'static str,
    pub location: &'static str,
    pub summary: &'static str,
    pub current: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Education {
    pub period: &'static str,
    pub school: &'static str,
    pub programme: &'static str,
    pub summary: &'static str,
    pub projects: &'static [&'static str],
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Bio {
    pub eyebrow: &'static str,
    pub intro: &'static str,
    pub paragraphs: &'static [&'static str],
    pub facts: &'static [BioFact],
    pub experience: &'static [Experience],
    pub education: &'static [Education],
    pub earlier_work: &'static str,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct UiCopy {
    pub skip_to_content: &'static str,
    pub open_menu: &'static str,
    pub close_menu: &'static str,
    pub view_project: &'static str,
    pub all_work: &'static str,
    pub all_notes: &'static str,
    pub home: &'static str,
    pub breadcrumb: &'static str,
    pub current_focus: &'static str,
    pub contact_details: &'static str,
    pub related_work: &'static str,
    pub previous_project: &'static str,
    pub next_project: &'static str,
    pub project_navigation: &'static str,
    pub screenshots_heading: &'static str,
    pub screenshots_intro: &'static str,
    pub screenshot_label: &'static str,
    pub open_screenshot: &'static str,
    pub previous_project_screenshot: &'static str,
    pub next_project_screenshot: &'static str,
    pub close_screenshot: &'static str,
    pub device_desktop: &'static str,
    pub device_tablet: &'static str,
    pub device_mobile: &'static str,
    pub not_found_title: &'static str,
    pub not_found_body: &'static str,
    pub problem: &'static str,
    pub solution: &'static str,
    pub highlights: &'static str,
    pub links: &'static str,
    pub result: &'static str,
    pub role: &'static str,
    pub period: &'static str,
    pub team: &'static str,
    pub related_notes: &'static str,
    pub focus_areas: &'static str,
    pub read_more: &'static str,
    pub deep_dives: &'static str,
    pub deep_dives_intro: &'static str,
    pub project_at_a_glance: &'static str,
    pub filter_label: &'static str,
    pub what_it_is: &'static str,
    pub what_it_handles: &'static str,
    pub migration_heading: &'static str,
    pub source: &'static str,
    pub releases: &'static str,
    pub source_on_github: &'static str,
    pub daily_summary: &'static str,
    pub shipping_devwp: &'static str,
    pub devwp_screenshots: &'static str,
    pub previous_screenshot: &'static str,
    pub next_screenshot: &'static str,
    pub primary_nav: &'static str,
    pub mobile_nav: &'static str,
    pub contact_consulting: &'static str,
    pub contact_elsewhere: &'static str,
    pub discuss_with_osolo: &'static str,
    pub support_on_kofi: &'static str,
    pub support_open_source: &'static str,
    pub opens_in_new_tab: &'static str,
    pub experience: &'static str,
    pub education: &'static str,
    pub present: &'static str,
    pub selected_projects: &'static str,
}

pub const SITE: Site = Site {
    name: "Max Trewhitt",
    handle: "@SpiZeak",
    role: "Co-Founder & CTO",
    headline: "I build software Swedish electricians depend on.",
    subheadline: "I'm Max Trewhitt. I lead engineering at Elezta and work as a full-stack web developer at Osolo. Most of my time goes into web platforms, native tooling, and the infrastructure underneath both.",
    motto: "An idiot admires complexity, a genius admires simplicity.",
    motto_author: "Terry A. Davis",
    footer_note: "Max Trewhitt • Built with Dioxus.",
    github_url: "https://github.com/SpiZeak",
    kofi_url: "https://ko-fi.com/spizeak",
    website_url: "https://trewhitt.au",
    github_cta: "GitHub",
};

/// Language metadata for the English build. The Swedish build at
/// `trewhitt.se` mirrors the same page in Swedish.
pub const LANGUAGE: &str = "en-AU";
pub const OG_LOCALE: &str = "en_AU";
pub const ALTERNATE_LANGUAGE: &str = "sv-SE";
pub const ALTERNATE_OG_LOCALE: &str = "sv_SE";
pub const SITE_DOMAIN: &str = "trewhitt.au";
pub const ALTERNATE_DOMAIN: &str = "trewhitt.se";
pub const ALTERNATE_URL: &str = "https://trewhitt.se";
/// Label for the header language link, written in the alternate language.
pub const ALTERNATE_LABEL: &str = "Svenska";
/// Label for the header language link when the current page is Swedish.
pub const LANGUAGE_LABEL: &str = "English";

pub const NAV_LINKS: &[NavLink] = &[
    NavLink {
        label: "Work",
        href: "/work",
    },
    NavLink {
        label: "Ventures",
        href: "/ventures",
    },
    NavLink {
        label: "Toolbox",
        href: "/notes",
    },
    NavLink {
        label: "About",
        href: "/about",
    },
    NavLink {
        label: "Contact",
        href: "/contact",
    },
];

pub const HERO_CTAS: &[Link] = &[
    Link {
        label: "See DevWP",
        href: "/work/devwp",
    },
    Link {
        label: "Open the toolbox",
        href: "/notes",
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
    release_line: "v0.16.0 · 34 releases · MIT",
    screenshots: &[
        Screenshot {
            alt: "The DevWP desktop app showing Docker service status, a site list, and per-site WordPress update counts.",
            caption: "DevWP 0.16.0: service health, site list, and WordPress update counts.",
        },
        Screenshot {
            alt: "The DevWP site detail view showing directory, URL, git activity, and WordPress core updates.",
            caption: "Site detail: directory, URL, git activity, and WordPress core updates.",
        },
    ],
    capabilities: &[
        "Single Rust binary with a Dioxus UI",
        "Docker Engine API through Bollard, no Docker CLI",
        "FrankenPHP, MariaDB, Redis, and Mailpit",
        "Per-site Caddy config, database, WP-CLI, and export/import",
        "Per-site WordPress update counts, git status, and activity",
        "CLI and GUI from the same binary",
    ],
};

/// DevWP as a work item. The rich case study still uses `DEVWP` and
/// `DEVWP_SECTION`; this entry lets the work index list and filter it.
pub const DEVWP_PROJECT: Project = Project {
    slug: "devwp",
    title: "DevWP",
    subtitle: "A local WordPress manager written in Rust",
    status: "Open source",
    role: "Creator & maintainer",
    period: "Ongoing",
    team: "Solo",
    result: "One Rust binary replaces the local shell scripts and Compose files.",
    related_notes: &["devwp-migration", "devwp-shared-stack"],
    categories: &[ProjectCategory::RustSystems, ProjectCategory::OpenSource],
    summary: DEVWP.description,
    tags: &["Rust", "Dioxus", "Docker", "WordPress"],
    problem: "Local WordPress setups were doing too much by hand: containers, databases, Caddy configs, WP-CLI, updates, and per-site ports.",
    solution: "DevWP talks to the Docker Engine API directly, runs one shared FrankenPHP, MariaDB, Redis, and Mailpit stack, and gives every site its own Caddy config, database, and webroot.",
    highlights: DEVWP.capabilities,
    links: &[
        Link {
            label: "Source",
            href: DEVWP.repo_url,
        },
        Link {
            label: "Releases",
            href: DEVWP.releases_url,
        },
    ],
};

pub const TEMPLATE: Template = Template {
    id: "template",
    name: "zola-tailwind",
    eyebrow: "Open source · MIT",
    title: "Every Zola site here starts from the same template.",
    description: "zola-tailwind is the boilerplate I clone before writing a line of a static site. Zola 0.22, Tailwind CSS v4, a blog with tags and pagination, and a Docker-only dev loop with no local Rust or Node. Spira Botanik, Gasjakten, and Gyllene Koppen all began as a clone of it.",
    repo_url: "https://github.com/SpiZeak/zola-tailwind",
    repo_cta: "Use the template",
    quick_start: &[
        "git clone https://github.com/SpiZeak/zola-tailwind",
        "cd zola-tailwind",
        "docker compose up",
    ],
    terminal_note: "Zola and Tailwind reload on save at http://localhost.",
    meta: "No local Rust or Node toolchain. MIT licensed.",
    built_with_label: "Sites built on it",
    built_with: &[
        Link {
            label: "Spira Botanik",
            href: "https://spirabotanik.se",
        },
        Link {
            label: "Gasjakten",
            href: "https://gasjakten.se",
        },
        Link {
            label: "Gyllene Koppen",
            href: "https://gyllenekoppen.se",
        },
    ],
};

pub const NOTES: &[Note] = &[
    Note {
        id: "devwp-migration",
        title: "Moving DevWP from Tauri to Dioxus",
        summary: "How DevWP moved from a Tauri and React stack to one Rust binary with Dioxus RSX, direct backend calls, and a simpler release path.",
        published: "2026-12-11",
        updated: "2026-12-11",
        body: "The old DevWP was a Tauri backend with a React and TypeScript renderer. The current version is one Rust binary. The React components became Dioxus RSX, the IPC layer disappeared, and the UI calls backend functions directly. The hard part was not the components. It was moving shared state into process-wide signals so Docker log streams and certificate threads could write to it safely. Packaging moved to cargo-packager, so the release path no longer includes a Node toolchain.",
    },
    Note {
        id: "devwp-shared-stack",
        title: "Why DevWP runs one shared stack",
        summary: "Why DevWP runs one shared FrankenPHP, MariaDB, Redis, and Mailpit stack for every local site instead of a full Compose stack per site.",
        published: "2026-12-11",
        updated: "2026-12-11",
        body: "Each site gets its own Caddy config, database, and webroot, but DevWP does not start a full Compose stack per site. One FrankenPHP container, one MariaDB container, one Redis container, and one Mailpit container run for the whole install. That keeps startup and memory predictable, and it matches how most local WordPress work actually happens. The tradeoff is that a broken shared service affects every site, so the service panel and health checks matter.",
    },
    Note {
        id: "two-apps-one-origin",
        title: "Two apps, one origin",
        summary: "How Spira Botanik and the Växtquizet Dioxus app share one origin without sharing a runtime, and what base_path broke along the way.",
        published: "2026-12-11",
        updated: "2026-12-11",
        body: "Spira Botanik and Växtquizet share spirabotanik.se but not a runtime. The static site owns the root cache; the Dioxus app is reverse-proxied under /quiz and ships its own manifest, icons, service worker, and lq-* caches. The root worker explicitly skips /quiz. The hard part was Dioxus fullstack's base_path: its server-fn client parsed the /quiz base path as a full URL and panicked on the first call. A small vendored patch was cheaper and safer than giving the app its own domain.",
    },
    Note {
        id: "one-cms-three-models",
        title: "Same CMS, three editing models",
        summary: "Three WordPress builds, three editing models: ACF blocks with Sage, fixed templates with Underscores, and full-site editing with Ona and WPML.",
        published: "2026-12-11",
        updated: "2026-12-11",
        body: "Fågelskyddsgruppen, Sveriges Tamfågelförening, and Ninjatay all run WordPress, but they need different editing models. Fågelskyddsgruppen is a Sage 10 and Acorn theme where editors compose pages from ACF blocks (hero, text, parallax, gallery, services, links, form, contacts) backed by a Tjänster post type. Sveriges Tamfågelförening is an Underscores theme with fixed page templates, ACF field groups, and custom post types for articles, bird meetups, and species. Ninjatay is a full-site-editing Ona child theme: the layout lives in block templates and global styles, and WPML keeps the Swedish and English pages in step. The first favors flexible composition, the second keeps a long-running association site predictable, and the third gives a small business an editor-first site with almost no custom PHP.",
    },
    Note {
        id: "print-without-slicer",
        title: "Quoting a print without a slicer",
        summary: "How Maxade Prints estimates weight and time from mesh volume and surface area, and when it uses exact 3MF slice data instead.",
        published: "2026-12-11",
        updated: "2026-12-11",
        body: "Maxade Prints estimates weight from mesh volume and surface area using the same shell, skin, and infill model as a slicer. A real MakerWorld slice at 156 g and 306 minutes produced a 162 g and 333 minute quote, close enough for pricing. When a 3MF carries slice_info.config, the app uses the exact grams and minutes instead. Structure-aware parsing matters: multi-plate MakerWorld exports lost up to three times the geometry before components and build transforms were honored.",
    },
    Note {
        id: "prices-without-browser",
        title: "Scraping prices without a browser",
        summary: "How Gasjakten scrapes 15 provider pages without a browser, shares one Rust core between a Worker and Axum, and verifies outliers.",
        published: "2026-12-11",
        updated: "2026-12-11",
        body: "Gasjakten scrapes 15 provider pages that share no format. The scrapers sit behind an HttpClient trait in a shared core crate, so the same code runs in a Cloudflare Worker and a local Axum server. The Worker writes D1 hourly; the API exposes history, trends, and stats, and a verification pass flags outliers before they reach the map. All sources run concurrently, and a failed selector records one failure instead of aborting the run.",
    },
    Note {
        id: "elezta-three-surfaces",
        title: "One product, three surfaces",
        summary: "How Elezta's app, admin panel, and marketing site share one Supabase schema and auth model while keeping provider secrets off the client.",
        published: "2026-12-11",
        updated: "2026-12-11",
        body: "Elezta is one product on three surfaces: the app for office and field work, the internal admin panel, and the public marketing site. They share one Supabase project, one Postgres schema, and one auth model. The app owns the schema, admin uses the same tables and edge functions, and the marketing site stays on Cloudflare Pages. Every external provider (Fortnox, Stripe, MCP) is called from an edge function, so no provider secret reaches the browser. The hard part is not the split, it is keeping the copies honest: shared helpers and migrations can drift when they live in two repositories. The direction is a single shared package plus CI checks that compare mirrored files before a deploy.",
    },
];

pub const NOTES_SECTION: SectionCopy = SectionCopy {
    id: "notes",
    title: "Notes",
    intro: "Short engineering notes on Rust, Dioxus, WordPress, Docker, and the tradeoffs behind the projects on this site.",
};

pub const TOOLBOX_SECTION: SectionCopy = SectionCopy {
    id: "toolbox",
    title: "Toolbox",
    intro:
        "The tools and languages I use, what I use them for, and the notes behind the decisions.",
};

pub const GROUPS_SECTION: SectionCopy = SectionCopy {
    id: "ventures",
    title: "Ventures",
    intro: "Elezta is the product company I co-founded. Osolo is the consultancy where I take on client work. Both run on the same engineering practice.",
};

pub const GROUPS: &[Group] = &[
    Group {
        name: "Elezta",
        role: "Co-Founder & CTO",
        summary: "Quoting, work orders, supplier catalogs, and Swish/Stripe invoicing for electrical contractors.",
        description: "I lead engineering across the whole product: the app for office and field work, the internal admin panel, and the public marketing site. The three surfaces share one Supabase project, one Postgres schema, and one auth model. Every external provider is called from an edge function, so no provider secret reaches the browser.",
        facts: &[
            GroupFact {
                label: "Role",
                value: "Co-founder & CTO",
            },
            GroupFact {
                label: "Status",
                value: "In production",
            },
            GroupFact {
                label: "Surfaces",
                value: "App, admin, marketing site",
            },
            GroupFact {
                label: "Stack",
                value: "React, Supabase, Cloudflare",
            },
        ],
        focus: &[
            "Quoting and invoicing with supplier price lists, ROT and grön teknik deductions",
            "Digital self-inspection with nine legal chapters and revision history",
            "EleztaCAD with symbols, layers, DXF export, and revision clouds",
            "Fortnox accounting and MCP-based AI access under company permissions",
        ],
        related: &[
            Link {
                label: "Elezta case study",
                href: "/work/elezta",
            },
            Link {
                label: "One product, three surfaces",
                href: "/notes/elezta-three-surfaces",
            },
        ],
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
        name: "Osolo",
        role: "Full-stack Web Developer & Consultant",
        summary: "Full-stack consultancy work on high-traffic WordPress, WooCommerce, membership platforms, and native iOS and Android apps.",
        description: "All consulting and contract work runs through Osolo, a web consultancy in Stockholm and Örebro. I work as a full-stack web developer on WordPress, WooCommerce, membership platforms, large multisite networks, and native apps for iOS and Android. The mobile work covers several membership brands that share one React Native codebase.",
        facts: &[
            GroupFact {
                label: "Role",
                value: "Full-stack web developer",
            },
            GroupFact {
                label: "Base",
                value: "Stockholm and Örebro",
            },
            GroupFact {
                label: "Focus",
                value: "WordPress, WooCommerce & React Native",
            },
            GroupFact {
                label: "Contact",
                value: "info@osolo.se",
            },
        ],
        focus: &[
            "Bedrock and Sage platforms with Composer-managed releases",
            "A 600+ site multisite network under one release model",
            "WooCommerce and membership sites with high traffic",
            "React Native apps for iOS and Android from one shared codebase",
            "Push notifications, crash reporting, and store releases for several membership brands",
            "Full-site-editing WordPress and WPML for bilingual sites",
        ],
        related: &[
            Link {
                label: "Enterprise WordPress platforms",
                href: "/work/enterprise-wordpress",
            },
            Link {
                label: "All work",
                href: "/work",
            },
        ],
        links: &[
            Link {
                label: "osolo.se",
                href: "https://osolo.se",
            },
            Link {
                label: "Contact",
                href: "https://osolo.se/kontakt/",
            },
        ],
    },
];

pub const PROJECTS_SECTION: SectionCopy = SectionCopy {
    id: "work",
    title: "Selected work",
    intro: "Live sites, open-source, and client work. Each case study covers the problem, what I built, who I built it with, and the result.",
};

pub const PROJECTS: &[Project] = &[
    Project {
        slug: "elezta",
        title: "Elezta",
        subtitle: "An operations platform for Swedish electrical contractors",
        status: "Live",
        role: "Co-Founder & CTO",
        period: "Ongoing",
        team: "Product team",
        result: "Quoting, invoicing, self-inspection, and CAD are in production with electrical contractors.",
        related_notes: &["elezta-three-surfaces"],
        categories: &[ProjectCategory::Sites, ProjectCategory::WebTooling],
        summary: "A SaaS platform for electrical contractors: projects, work orders, time reporting, quotes, invoicing, supplier catalogs, digital self-inspection, 2D CAD, Fortnox accounting, and MCP-based AI access. I co-founded Elezta and lead engineering across the app, admin, and public site.",
        tags: &["React", "TypeScript", "Supabase", "PostgreSQL", "Cloudflare"],
        problem: "An electrical contractor's day is spread across paper forms, spreadsheets, supplier portals, accounting software, and a separate tool for each step. Self-inspection is a legal requirement but is often still documented on paper, and every quote has to be rebuilt from supplier prices that move.",
        solution: "One product across three codebases: a React 19 SPA for office and field work, an internal admin panel, and a marketing site on Cloudflare Pages. Supabase supplies Postgres, auth, storage, edge functions, and row-level security. A provider-neutral Fortnox integration handles accounting, and an MCP server lets ChatGPT and Claude read or change Elezta data under the company's permissions.",
        highlights: &[
            "Quote and invoice flows with supplier price lists, ROT and grön teknik deductions, and Stripe billing for seats and add-ons",
            "Digital self-inspection with a question guide, nine legal chapters, locking, revision history, and review reminders",
            "EleztaCAD: 2D electrical drawings with symbols, layers, multiple sheets, DXF export, and revision clouds",
            "Fortnox OAuth, MCP Core and Pro AI access, and row-level security across the shared database",
        ],
        links: &[
            Link {
                label: "elezta.se",
                href: "https://elezta.se",
            },
            Link {
                label: "app.elezta.se",
                href: "https://app.elezta.se",
            },
        ],
    },
    Project {
        slug: "spira-botanik",
        title: "Spira Botanik",
        subtitle: "A Swedish plant library with an English edition",
        status: "Live",
        role: "Design & development",
        period: "2026",
        team: "Solo",
        result: "131 species profiles and 71 English translations ship as one static site, with the quiz app isolated under /quiz.",
        related_notes: &["two-apps-one-origin"],
        categories: &[ProjectCategory::Sites, ProjectCategory::WebTooling],
        summary: "A Swedish plant library with an English edition: 131 species profiles, care guides, a four-question plant finder, and a comparison tray, served as a static Zola site.",
        tags: &["Zola", "Tailwind CSS", "Tera", "PWA", "AVIF"],
        problem: "A plant library lives or dies on browsing speed and trust. Every species needs consistent care data, the Swedish and English editions must stay in step, and the site also has to host a separate Rust app under /quiz without the two service workers fighting over caches.",
        solution: "Structured Zola content drives typed frontmatter for light, water, humidity, difficulty, pet safety, and size. Tailwind and small vanilla scripts handle search, comparison, and the finder, while a scoped service worker precaches the public pages and explicitly leaves /quiz to its own app.",
        highlights: &[
            "131 Swedish species profiles and 71 English translations, plus six care guides in both languages",
            "Plant finder scores the houseplant library against light, effort, pets, and placement",
            "Compare tray holds up to three plants in localStorage; search uses a Swedish lunr stemmer",
            "AVIF hero images at multiple widths, with cache-first assets and network-first pages",
        ],
        links: &[
            Link {
                label: "spirabotanik.se",
                href: "https://spirabotanik.se",
            },
            Link {
                label: "Plant library",
                href: "https://spirabotanik.se/vaxter/",
            },
            Link {
                label: "Built on zola-tailwind",
                href: "https://github.com/SpiZeak/zola-tailwind",
            },
        ],
    },
    Project {
        slug: "vaxtquizet",
        title: "Växtquizet",
        subtitle: "Quaestio, a Rust quiz app at spirabotanik.se/quiz",
        status: "Live",
        role: "Development",
        period: "2026",
        team: "Solo",
        result: "120 species, graded exams, and offline practice in an installable app at spirabotanik.se/quiz.",
        related_notes: &["two-apps-one-origin"],
        categories: &[ProjectCategory::Sites, ProjectCategory::RustSystems],
        summary: "A Dioxus fullstack training app for Latin plant names: 120 species, graded exams, multiple-choice standort questions, memory drills, history, and stats.",
        tags: &["Rust", "Dioxus", "Axum", "SQLite", "PWA"],
        problem: "Learning plant names needs more than a flashcard list: graded exams, repeated practice, and a record of weak species. The app also has to live under /quiz on a site that already owns the origin root and its own service worker.",
        solution: "One Dioxus 0.7 fullstack binary renders the client and the server functions, with SQLite for accounts, attempts, and active exams. Argon2 hashes passwords, exam answers autosave, and the app ships its own manifest, icons, and service worker under /quiz.",
        highlights: &[
            "120 species across perennials, trees, shrubs, and evergreens, with hints and mnemonics",
            "Exam grading S–F, standort multiple choice, practice, memory, history, and stats",
            "Argon2 auth, no-store SSR responses, and a vendored dioxus-fullstack fix for base_path",
            "Installable PWA with offline support and its own lq-* cache family",
        ],
        links: &[
            Link {
                label: "spirabotanik.se/quiz",
                href: "https://spirabotanik.se/quiz",
            },
            Link {
                label: "About the app",
                href: "https://spirabotanik.se/app/",
            },
        ],
    },
    Project {
        slug: "gasjakten",
        title: "Gasjakten",
        subtitle: "CNG and biogas price tracking for Sweden",
        status: "Live",
        role: "Development",
        period: "2026",
        team: "Solo",
        result: "15 sources scraped hourly into D1, with outlier checks before prices reach the map.",
        related_notes: &["prices-without-browser"],
        categories: &[ProjectCategory::Sites, ProjectCategory::RustSystems],
        summary: "A price tracker for vehicle gas: a Rust Cloudflare Worker scrapes 15 provider sources every hour into D1, and a Zola front end compares stations, history, and trends.",
        tags: &["Rust", "Cloudflare Workers", "D1", "Zola", "Leaflet"],
        problem: "CNG and biogas prices are scattered across municipal and supplier pages with no common format. A useful comparison needs normalized prices, station coordinates, history, and a way to notice a bad scrape before it reaches the map.",
        solution: "A shared Rust core holds the provider scrapers behind an HttpClient trait, so the same code runs in a Cloudflare Worker and a standalone Axum server. The Worker writes D1 on an hourly cron; Pages Functions expose prices, trends, stats, and reports, and station pages render SVG history charts.",
        highlights: &[
            "15 provider scrapers, an hourly cron, and D1 migrations shared with a standalone Axum/SQLite build",
            "Leaflet map with priced stations and gray markers for the Energigas station directory",
            "Outlier verification, scrape health, and visitor reports with a honeypot and in-memory throttle",
            "Swedish and English UI with search, type filters, distance sort, and a cost calculator",
        ],
        links: &[
            Link {
                label: "gasjakten.se",
                href: "https://gasjakten.se",
            },
            Link {
                label: "Data sources",
                href: "https://gasjakten.se/om-tjansten/data-och-kallor/",
            },
            Link {
                label: "Built on zola-tailwind",
                href: "https://github.com/SpiZeak/zola-tailwind",
            },
        ],
    },
    Project {
        slug: "maxade-prints",
        title: "Maxade Prints",
        subtitle: "A self-service 3D printing portal at maxadeprints.se",
        status: "Live",
        role: "Development",
        period: "2026",
        team: "Solo",
        result: "Slicer-aware quotes within a few percent of a real slice, with live printer status and a public model library.",
        related_notes: &["print-without-slicer"],
        categories: &[ProjectCategory::Sites, ProjectCategory::RustSystems],
        summary: "A Dioxus fullstack portal for a home print farm: upload an STL or 3MF, get a slicer-aware quote, follow the queue live, and browse a library of printed models.",
        tags: &["Rust", "Dioxus", "SQLite", "WebGL2", "Moonraker"],
        problem: "Quoting a print by hand means opening a slicer, weighing the model, and guessing queue time. Customers then have to ask for status, and the printer's real state lives in Moonraker rather than the shop.",
        solution: "The quote engine estimates weight from mesh volume and surface area, reads exact values from 3MF slice metadata when present, and prices material, quality, infill, setup, and express fees. Dioxus server functions and SQLite persist orders; a WebSocket pushes changes; Moonraker supplies live printer progress and queue estimates.",
        highlights: &[
            "Structure-aware STL/3MF parsing, including components and build transforms, with a calibrated weight/time model",
            "Custom WebGL2 STL preview with no three.js, plus a public library of past prints",
            "Admin queue with cookie auth, editable fees, Mailgun order emails, and live Moonraker status",
            "Single Axum binary and SQLite database, deployed in Docker with persistent /data",
        ],
        links: &[
            Link {
                label: "maxadeprints.se",
                href: "https://maxadeprints.se",
            },
            Link {
                label: "Model library",
                href: "https://maxadeprints.se/bibliotek",
            },
        ],
    },
    Project {
        slug: "gyllene-koppen",
        title: "Gyllene Koppen",
        subtitle: "A coffee guide and recipe library in Swedish",
        status: "Live",
        role: "Design & development",
        period: "2026",
        team: "Solo",
        result: "Ten drinks and three guides in one consistent recipe format, with no client framework.",
        related_notes: &[],
        categories: &[ProjectCategory::Sites, ProjectCategory::WebTooling],
        summary: "A compact coffee reference: espresso drinks, pour-over and brew guides, each with grind, temperature, ratio, and equipment in a consistent recipe format.",
        tags: &["Zola", "Tailwind CSS", "Tera", "SEO"],
        problem: "Coffee recipes are usually buried in long articles, and the numbers that matter (dose, grind, temperature, time) are formatted differently on every site. A home brewer needs to compare methods at a glance.",
        solution: "Zola sections and typed frontmatter give every drink and guide the same fields. Tera partials render the recipe cards and guide links, Tailwind handles the warm light and dark design, and a pre-paint script applies the saved theme without a flash.",
        highlights: &[
            "Ten drink profiles across espresso, pour-over, and bryggkaffe",
            "Three step-by-step guides with equipment lists and a consistent recipe card",
            "Dark and light themes with a no-flash boot script and no client framework",
        ],
        links: &[
            Link {
                label: "gyllenekoppen.se",
                href: "https://gyllenekoppen.se",
            },
            Link {
                label: "GitHub",
                href: "https://github.com/SpiZeak/gyllenekoppen",
            },
            Link {
                label: "Built on zola-tailwind",
                href: "https://github.com/SpiZeak/zola-tailwind",
            },
        ],
    },
    Project {
        slug: "fagelskyddsgruppen",
        title: "Fågelskyddsgruppen",
        subtitle: "A bird-control service site for property owners",
        status: "Client",
        role: "Development",
        period: "2026",
        team: "Client team",
        result: "Editors publish services, galleries, and contacts from ACF blocks without touching layout code.",
        related_notes: &["one-cms-three-models"],
        categories: &[ProjectCategory::ClientWork, ProjectCategory::WebTooling],
        summary: "A Swedish service site for bird control and prevention: a Sage 10 theme, structured service pages, ACF page blocks, and quote-request forms.",
        tags: &["WordPress", "Roots Sage", "ACF", "Blade", "Bootstrap"],
        problem: "A service business needs its own staff to publish new services, galleries, and contact people without breaking the layout. Every service page also has to stay consistent enough to compare and request a quote.",
        solution: "The site runs a Roots Sage 10 theme with Acorn and Blade views. ACF blocks cover hero, text, parallax, gallery, services, links, forms, and contact lists; a Tjänster post type drives service archives, single pages, and service navigation; Ninja Forms handle quote requests.",
        highlights: &[
            "Sage 10 and Acorn/Blade theme with ACF Gutenberg blocks and options pages",
            "Custom Tjänster post type with service archive, single pages, and service navigation",
            "Editor-managed hero image or video, parallax, gallery, links, form, and contact blocks",
            "Ninja Forms quote requests and Yoast breadcrumbs",
        ],
        links: &[
            Link {
                label: "fagelskyddsgruppen.se",
                href: "https://fagelskyddsgruppen.se",
            },
            Link {
                label: "Services",
                href: "https://fagelskyddsgruppen.se/tjanster/",
            },
        ],
    },
    Project {
        slug: "sveriges-tamfagelforening",
        title: "Sveriges Tamfågelförening",
        subtitle: "A membership site for a Swedish domestic-bird association",
        status: "Client",
        role: "Development",
        period: "2026",
        team: "Client team",
        result: "A volunteer-run association publishes news, events, species, and memberships without a developer.",
        related_notes: &["one-cms-three-models"],
        categories: &[ProjectCategory::ClientWork, ProjectCategory::WebTooling],
        summary: "A long-running association site with news, articles, bird meetups, species pages, a board directory, and a Swish-based membership flow.",
        tags: &["WordPress", "Underscores", "ACF", "Sass", "Contact Form 7"],
        problem: "A volunteer-run association needs to publish news, events, articles, and board contacts without a developer, and membership signup has to work for people paying by Swish.",
        solution: "A custom Underscores theme uses fixed page templates and ACF field groups for the front page, association pages, board, benefits, header, and footer. Custom post types cover articles, bird meetups, and species; a three-step onboarding slider collects member details and shows the Swish QR code.",
        highlights: &[
            "Custom Underscores theme with a Gulp/Sass build and Fontello icon set",
            "Post types for artiklar, fågelträffar, and arter, with ACF fields for dates, locations, and metadata",
            "Three-step membership flow with Contact Form 7 and a Swish QR payment step",
            "Board directory plus fixed templates for the association, benefits, rules, and links pages",
        ],
        links: &[
            Link {
                label: "sverigestamfagel.se",
                href: "https://sverigestamfagel.se",
            },
            Link {
                label: "Become a member",
                href: "https://sverigestamfagel.se/bli-medlem/",
            },
        ],
    },
    Project {
        slug: "ninjatay",
        title: "Ninjatay",
        subtitle: "A bilingual site for rope access, rigging, and high-altitude rescue",
        status: "Client",
        role: "Development",
        period: "2026",
        team: "Client team",
        result: "A bilingual, editor-managed site for a rope-access specialist, with no custom build pipeline.",
        related_notes: &["one-cms-three-models"],
        categories: &[ProjectCategory::ClientWork, ProjectCategory::WebTooling],
        summary: "A Swedish and English business site for a rope-access specialist, built as a full-site-editing WordPress child theme with WPML.",
        tags: &["WordPress", "Full Site Editing", "Ona", "WPML", "Yoast"],
        problem: "A specialist working at height needs a compact site that explains technical services, builds trust, and works in both Swedish and English without a heavy build pipeline.",
        solution: "A block-based Ona child theme keeps the layout in editor-managed templates and global styles, with a small custom style layer. WPML handles the Swedish and English pages, Yoast covers multilingual SEO, and WebP conversion, page caching, SMTP mail, and login-attempt limiting cover the operational side.",
        highlights: &[
            "Full-site-editing Ona child theme with a custom style layer",
            "Swedish and English pages managed through WPML, with multilingual SEO",
            "Editor-managed home, about, and contact pages built from block templates",
            "WebP conversion, page caching, SMTP mail, and login-attempt limiting",
        ],
        links: &[
            Link {
                label: "ninjatay.com",
                href: "https://ninjatay.com",
            },
            Link {
                label: "English",
                href: "https://ninjatay.com/en/",
            },
        ],
    },
    Project {
        slug: "upstream-rust",
        title: "Upstream Rust",
        subtitle: "rust-analyzer assists moved onto SyntaxEditor",
        status: "Upstream",
        role: "Contributor",
        period: "2026",
        team: "Open source",
        result: "Both changes are merged upstream and ship with the official language server.",
        related_notes: &[],
        categories: &[ProjectCategory::RustSystems, ProjectCategory::OpenSource],
        summary: "Two merged changes in rust-lang/rust-analyzer: migrate the generate_derive and fix_visibility assists to SyntaxEditor, the API newer assists already use.",
        tags: &["Rust", "rust-analyzer", "SyntaxEditor", "Developer tooling"],
        problem: "rust-analyzer is moving its assists onto SyntaxEditor, but not every assist has made the switch. The old paths still edit syntax trees by hand, which is harder to keep correct and consistent with the rest of the editor.",
        solution: "I migrated two assists, generate_derive and fix_visibility, onto SyntaxEditor and updated their tests. Both changes were reviewed and merged upstream instead of living in a private fork.",
        highlights: &[
            "Merged rust-lang/rust-analyzer#21720: migrate generate_derive to SyntaxEditor",
            "Merged rust-lang/rust-analyzer#21710: migrate fix_visibility to SyntaxEditor",
            "Removed hand-rolled syntax tree edits in favor of the editor API used by newer assists",
            "Two small, focused changes that ship to every editor using the official language server",
        ],
        links: &[
            Link {
                label: "PR #21720",
                href: "https://github.com/rust-lang/rust-analyzer/pull/21720",
            },
            Link {
                label: "PR #21710",
                href: "https://github.com/rust-lang/rust-analyzer/pull/21710",
            },
            Link {
                label: "rust-lang/rust-analyzer",
                href: "https://github.com/rust-lang/rust-analyzer",
            },
        ],
    },
    Project {
        slug: "embedded-rust",
        title: "Elbil",
        subtitle: "A BLE-driven children's car on Ariel OS and nRF54L15",
        status: "Prototype",
        role: "Development",
        period: "2026",
        team: "Solo",
        result: "The car drives over BLE with fail-safe cutouts, a host-tested core, and an offline remote.",
        related_notes: &[],
        categories: &[ProjectCategory::RustSystems],
        summary: "A children's electric car rebuilt around a Seeed XIAO nRF54L15 running Ariel OS, with a Web Bluetooth PWA as the remote and a safety-first firmware layer for propulsion, steering, and battery monitoring.",
        tags: &["Rust", "Ariel OS", "nRF54L15", "Web Bluetooth", "Embassy"],
        problem: "A stock ride-on car has no remote control, no telemetry, and no safe way to stop when the link drops. The firmware also has to drive two 15 A H-bridges, read the throttle, gear selector, and dashboard buttons, and keep a phone connected over BLE without Wi-Fi.",
        solution: "The firmware runs async Rust on Ariel OS and exposes a GATT peripheral with numeric-compare pairing. A shared no_std core holds the frame protocol and command arbitration, so the same logic is unit-tested on the host. A Vite and React PWA drives the car over Web Bluetooth and precaches its assets for offline use.",
        highlights: &[
            "Seeed XIAO nRF54L15 firmware on Ariel OS, built for the car and a bench board in CI",
            "Two EN/PWML H-bridges behind a 4-channel optocoupler, with soft-start/stop ramps and a dead man's switch",
            "BLE numeric-compare pairing, local throttle/gear/button input over MCP23017, and SAADC battery monitoring",
            "Installable Web Bluetooth PWA with D-pad, speed settings, horn, playlist, offline cache, and a mock transport for development",
        ],
        links: &[
            Link {
                label: "GitLab repository",
                href: "https://git.trewhitt.se/max/elbil",
            },
            Link {
                label: "Ariel OS",
                href: "https://ariel-os.github.io/",
            },
        ],
    },
    Project {
        slug: "enterprise-wordpress",
        title: "Enterprise WordPress Platforms",
        subtitle: "Bedrock, Sage, and a 600+ site network",
        status: "Production",
        role: "Senior web developer",
        period: "Ongoing",
        team: "Agency team",
        result: "A 600+ site multisite network under one Composer-managed release model.",
        related_notes: &[],
        categories: &[
            ProjectCategory::ClientWork,
            ProjectCategory::WebTooling,
            ProjectCategory::OpenSource,
        ],
        summary: "Bedrock and Sage platforms for high-traffic WordPress, WooCommerce, membership sites, and a 600+ site multisite network, with shared tooling for the problems that recur across every install.",
        tags: &["Bedrock", "Sage", "Multisite", "WooCommerce", "Composer"],
        problem: "A 600+ site multisite network turns every plugin update, theme change, and configuration drift into a network-wide risk. Running each site as a separate snowflake makes releases slow and fixes inconsistent.",
        solution: "The network runs on Roots Bedrock with Composer-managed dependencies and Sage themes with versioned asset builds. Shared must-use plugins and deployment scripts handle recurring platform needs once, and changes go through the same release path for every site.",
        highlights: &[
            "600+ site WordPress multisite network under one release model",
            "Bedrock and Sage with Composer-managed dependencies and versioned theme builds",
            "Shared must-use plugins and deployment tooling for recurring platform problems",
            "WooCommerce and membership sites kept on the same operational baseline",
        ],
        links: &[Link {
            label: "GitHub profile",
            href: "https://github.com/SpiZeak",
        }],
    },
];

pub const STACK_SECTION: SectionCopy = SectionCopy {
    id: "stack",
    title: "Tools and languages",
    intro: "The parts of the stack I reach for most, grouped by where they belong. Not a complete inventory, and not a ranking.",
};

pub const STACK_GROUPS: &[StackGroup] = &[
    StackGroup {
        label: "Languages",
        description: "Rust is the default. TypeScript, JavaScript, PHP, Go, and C/C++ follow the project, and SQL and Bash show up wherever they are the right tool.",
        items: &["Rust", "TypeScript", "JavaScript", "PHP", "Go", "C/C++", "SQL", "Bash"],
    },
    StackGroup {
        label: "Daily",
        description: "Most days start in a terminal: Rust and Dioxus for new tools, DevWP and Docker for local WordPress, Bun for TypeScript scripts, and EndeavourOS underneath.",
        items: &[
            "Rust",
            "Dioxus",
            "DevWP",
            "Docker",
            "Bun",
            "Linux (EndeavourOS)",
        ],
    },
    StackGroup {
        label: "Web & product",
        description: "React and TypeScript carry the product UI: Vite and React Router for the app, Next.js for server-rendered pages, Electron for desktop, PWA for installable web apps, and Tailwind and Radix for the interface.",
        items: &[
            "React",
            "React Router",
            "Vite",
            "Next.js",
            "Zola",
            "Tailwind CSS",
            "Radix UI",
            "Supabase",
            "Electron",
            "PWA",
        ],
    },
    StackGroup {
        label: "Mobile",
        description: "React Native carries the shared iOS and Android apps for several membership brands. Redux holds app state, Firebase handles messaging, Sentry and Intercom cover crashes and support, and Xcode Cloud ships the builds.",
        items: &[
            "React Native",
            "Redux",
            "Firebase",
            "Sentry",
            "Intercom",
            "Xcode Cloud",
            "iOS",
            "Android",
        ],
    },
    StackGroup {
        label: "WordPress & PHP",
        description: "Client sites run on WordPress with Bedrock, Sage, Acorn, and Blade templates, plus WooCommerce for shops. Laravel covers PHP applications outside WordPress, and FrankenPHP and Caddy serve both locally.",
        items: &[
            "WordPress",
            "WooCommerce",
            "Laravel",
            "Roots Bedrock",
            "Sage",
            "Acorn",
            "Blade",
        ],
    },
    StackGroup {
        label: "Data",
        description: "PostgreSQL and Supabase for product data, SQLite for local tools, MySQL and MariaDB for WordPress and Go services, D1 at the edge, and Redis when a cache is needed.",
        items: &[
            "PostgreSQL",
            "Supabase",
            "SQLite",
            "MySQL",
            "MariaDB",
            "Cloudflare D1",
            "Redis",
        ],
    },
    StackGroup {
        label: "Runtime & infrastructure",
        description: "Axum for long-running Rust services, Cloudflare Workers and Pages for edge work, Bun and Node for scripts and servers, and Docker with Caddy for deployments.",
        items: &[
            "Axum",
            "Cloudflare Workers",
            "Cloudflare Pages",
            "Bun",
            "Node.js",
            "Docker",
            "Caddy",
            "FrankenPHP",
        ],
    },
    StackGroup {
        label: "Embedded & networking",
        description: "Embassy and Ariel OS for Rust firmware, probe-rs for flashing and debugging, ESP-IDF and Zephyr for C projects, and OpenWrt for router builds.",
        items: &[
            "Embassy",
            "Ariel OS",
            "probe-rs",
            "ESP-IDF",
            "Zephyr",
            "nRF Connect SDK",
            "OpenWrt",
        ],
    },
    StackGroup {
        label: "Tooling",
        description: "Cargo, clippy, and rust-analyzer for Rust, Composer and WP-CLI for WordPress, Biome and Playwright for TypeScript, and Git for everything.",
        items: &[
            "Cargo",
            "clippy",
            "rust-analyzer",
            "Composer",
            "WP-CLI",
            "Biome",
            "Playwright",
            "Git",
        ],
    },
];

pub const TECHNOLOGIES: &[Technology] = &[
    Technology {
        slug: "rust",
        name: "Rust",
        monogram: "R",
        eyebrow: "Language",
        tagline: "The language I reach for when a tool has to last.",
        intro: "I use Rust for native tools, services, WebAssembly, and embedded firmware. It is the default when the result has to ship as a single binary and keep working without a runtime to maintain.",
        facts: &[
            GroupFact {
                label: "Role",
                value: "Primary language",
            },
            GroupFact {
                label: "Used in",
                value: "DevWP, Gasjakten, Växtquizet, Elbil, Lumitide",
            },
            GroupFact {
                label: "Runs on",
                value: "Linux, Cloudflare Workers, nRF54L15",
            },
            GroupFact {
                label: "Tooling",
                value: "cargo, clippy, rust-analyzer",
            },
        ],
        sections: &[
            TechnologySection {
                title: "Why I use it",
                body: "Rust covers the whole path from a command-line tool to an HTTP service to firmware. Ownership removes a class of runtime bugs, exhaustive errors make failure paths explicit, and releases are static binaries with nothing to install.",
                points: &[
                    "No garbage collector and no runtime: one binary per tool",
                    "Ownership and exhaustive errors make concurrency and failure paths explicit",
                    "Cargo, clippy, and rust-analyzer keep the feedback loop short",
                    "One language from CLI and web services to embedded firmware",
                ],
            },
            TechnologySection {
                title: "How I use it",
                body: "DevWP is a single Rust binary with a Dioxus UI. Gasjakten runs the same scraper core in a Cloudflare Worker and an Axum server. Växtquizet and Maxade Prints are Dioxus fullstack apps with SQLite, and Elbil is Ariel OS firmware on an nRF54L15.",
                points: &[
                    "DevWP: Docker Engine API, a Dioxus UI, and one binary for desktop",
                    "Gasjakten: shared provider scrapers in a Cloudflare Worker and an Axum server",
                    "Växtquizet and Maxade Prints: Dioxus fullstack, SQLite, and Axum",
                    "Elbil: async Rust on Ariel OS with Embassy and probe-rs",
                ],
            },
            TechnologySection {
                title: "Why others use it",
                body: "Rust has moved from systems programming into browsers, cloud infrastructure, developer tools, and embedded devices. It is chosen where correctness, memory use, and predictable latency matter, and the ecosystem now covers web services, WebAssembly, and firmware.",
                points: &[
                    "Operating systems, browsers, and infrastructure components",
                    "Cloud services and serverless runtimes, including Cloudflare Workers",
                    "Developer tools such as rust-analyzer and ripgrep",
                    "Embedded firmware through Embassy and similar crates",
                ],
            },
            TechnologySection {
                title: "Where it fits less well",
                body: "Rust is not the shortest path for a small script or a CMS-backed site. Compile times and a strict type system have a cost, and a team that mostly edits content may move faster in PHP or TypeScript. I still choose Rust when the tool will be maintained.",
                points: &[],
            },
        ],
        related: &[
            Link {
                label: "DevWP",
                href: "/work/devwp",
            },
            Link {
                label: "Gasjakten",
                href: "/work/gasjakten",
            },
            Link {
                label: "Växtquizet",
                href: "/work/vaxtquizet",
            },
            Link {
                label: "Elbil",
                href: "/work/embedded-rust",
            },
        ],
        links: &[
            Link {
                label: "rust-lang.org",
                href: "https://www.rust-lang.org",
            },
            Link {
                label: "The Rust Programming Language",
                href: "https://doc.rust-lang.org/book/",
            },
            Link {
                label: "Rust by Example",
                href: "https://doc.rust-lang.org/rust-by-example/",
            },
        ],
    },
    Technology {
        slug: "wordpress",
        name: "WordPress",
        monogram: "W",
        eyebrow: "Platform",
        tagline: "The platform behind most of my client work.",
        intro: "I build on WordPress when a site has to be handed to an editorial team, run for years, and survive real traffic without a custom admin. It is the default for content-heavy client work.",
        facts: &[
            GroupFact {
                label: "Role",
                value: "Client platform",
            },
            GroupFact {
                label: "Used in",
                value: "Fågelskyddsgruppen, Sveriges Tamfågelförening, Ninjatay, Enterprise WordPress",
            },
            GroupFact {
                label: "Stack",
                value: "Bedrock, Sage, ACF, WooCommerce, WPML",
            },
            GroupFact {
                label: "Runtime",
                value: "PHP, MySQL or MariaDB",
            },
        ],
        sections: &[
            TechnologySection {
                title: "Why I use it",
                body: "WordPress gives editors a familiar interface, a mature plugin ecosystem, and a server-side runtime that is easy to host. That matters for associations and businesses that publish continuously and do not want a bespoke CMS.",
                points: &[
                    "Editors can publish without a developer",
                    "Mature hosting, caching, and plugin ecosystem",
                    "ACF and custom post types keep structured content in the admin",
                    "WooCommerce and membership plugins cover common business needs",
                ],
            },
            TechnologySection {
                title: "How I use it",
                body: "I build with Roots Bedrock, Sage, and Acorn where the project allows it: Composer-managed dependencies, Blade templates, and ACF blocks. A 600+ site network shares must-use plugins and one release path. WPML keeps bilingual sites in step, and WooCommerce and membership flows cover commerce.",
                points: &[
                    "Roots Bedrock, Sage, and Acorn with Composer and Blade",
                    "ACF blocks and custom post types for editor-managed pages",
                    "A 600+ site multisite network under one release model",
                    "WPML for Swedish and English, plus WooCommerce and membership flows",
                ],
            },
            TechnologySection {
                title: "Why others use it",
                body: "WordPress runs a large share of the public web because it is open source, well documented, and supported by hosts and agencies everywhere. The plugin ecosystem covers commerce, membership, SEO, and multilingual publishing, and the REST API makes it usable as a backend for another front end.",
                points: &[
                    "Open source with a large agency and host ecosystem",
                    "Themes, plugins, and block patterns for common needs",
                    "REST API and headless setups when another front end is needed",
                    "A large pool of editors and developers who already know it",
                ],
            },
            TechnologySection {
                title: "Where it fits less well",
                body: "WordPress is a poor fit when the product needs a custom data model, tight real-time behaviour, or performance guarantees that the plugin stack cannot provide. For a SaaS product I would choose a typed application stack; for a content site with editors, WordPress is usually the cheaper and more durable choice.",
                points: &[],
            },
        ],
        related: &[
            Link {
                label: "Enterprise WordPress Platforms",
                href: "/work/enterprise-wordpress",
            },
            Link {
                label: "Fågelskyddsgruppen",
                href: "/work/fagelskyddsgruppen",
            },
            Link {
                label: "Sveriges Tamfågelförening",
                href: "/work/sveriges-tamfagelforening",
            },
            Link {
                label: "Ninjatay",
                href: "/work/ninjatay",
            },
        ],
        links: &[
            Link {
                label: "wordpress.org",
                href: "https://wordpress.org",
            },
            Link {
                label: "Developer resources",
                href: "https://developer.wordpress.org",
            },
            Link {
                label: "Roots",
                href: "https://roots.io",
            },
        ],
    },
];

pub const CONNECT_SECTION: SectionCopy = SectionCopy {
    id: "contact",
    title: "Contact",
    intro:
        "Contact Max Trewhitt for Rust, Dioxus, and WordPress work. Consulting and contract engagements run through Osolo in Stockholm and Örebro.",
};

pub const CONNECT_LINKS: &[ConnectLink] = &[ConnectLink {
    label: "GitHub",
    href: "https://github.com/SpiZeak",
    handle: "@SpiZeak",
    description: "Open-source work, DevWP, and upstream changes.",
}];

pub const CONSULTING: Consulting = Consulting {
    name: "Osolo",
    role: "Web consultancy in Stockholm and Örebro",
    url: "https://osolo.se/kontakt/",
    email: "max@trewhitt.au",
    phone: "08-551 173 30",
    phone_href: "tel:+46855117330",
    summary: "All consulting and contract work goes through Osolo, from new enquiries to ongoing engagements.",
};

pub const BIO: Bio = Bio {
    eyebrow: "About",
    intro: "I build web platforms and native tools, mostly in Rust, TypeScript, React, and WordPress. I co-founded Elezta in 2026 and lead engineering there, and I work as a full-stack web developer at Osolo.",
    paragraphs: &[
        "I'm Max Trewhitt. I co-founded Elezta in 2026 and lead engineering there, where we build an operations platform for Swedish electrical contractors: quoting, work orders, time reporting, invoicing, self-inspection, and CAD. I work across the app, admin, and public site.",
        "I'm employed at Osolo, a web consultancy in Stockholm and Örebro, where I work as a full-stack web developer on WordPress, WooCommerce, membership platforms, multisite networks, and React/Node applications. I also maintain native iOS and Android apps in React Native for several membership brands, built from one shared codebase. I work in agile cross-functional teams and care about fast, maintainable interfaces.",
        "I build my own tools too. DevWP is the main one: a local WordPress manager written in Rust, with a Dioxus UI, Docker services, and a single binary that replaces a pile of shell scripts. I also maintain zola-tailwind, the Zola and Tailwind boilerplate behind the Zola sites here.",
        "I prefer small systems with clear boundaries. Most of my stack is Rust, TypeScript, Docker, SQLite, and Linux. I care about tools that stay out of the way, sites that load quickly, and infrastructure that can be understood by the person who inherits it.",
        "The site is bilingual: English at trewhitt.au and Swedish at trewhitt.se. The notes are short write-ups on decisions I have had to explain more than once.",
    ],
    facts: &[
        BioFact {
            label: "Current focus",
            value: "Elezta, DevWP, Osolo",
        },
        BioFact {
            label: "Employer",
            value: "Osolo",
        },
        BioFact {
            label: "Languages",
            value: "English, Swedish",
        },
        BioFact {
            label: "Citizenship",
            value: "Australian, Swedish",
        },
        BioFact {
            label: "Open source",
            value: "@SpiZeak",
        },
    ],
    experience: &[
        Experience {
            period: "Jul 2026-present",
            role: "Co-founder & CTO",
            company: "Elezta",
            location: "",
            summary: "Co-founder and CTO of an operations platform for Swedish electrical contractors, covering quoting, work orders, time reporting, invoicing, self-inspection, and CAD. I work across the app, admin panel, and public site.",
            current: true,
        },
        Experience {
            period: "May 2018-present",
            role: "Web developer",
            company: "Osolo Consultant Group AB",
            location: "Stockholm",
            summary: "Client web applications and interfaces across WordPress, WooCommerce, membership platforms, multisite networks, React, Node, PWAs, and React Native apps for iOS and Android, delivered in agile cross-functional teams.",
            current: true,
        },
        Experience {
            period: "Nov 2017-Mar 2018",
            role: "WordPress developer, LIA",
            company: "Lightweb AB",
            location: "Stockholm",
            summary: "Custom WordPress themes and plugins, performance work, support, and an internal project during the LIA placement.",
            current: false,
        },
        Experience {
            period: "Apr-Jun 2017",
            role: "Front-end developer, project",
            company: "Robotkodarn / Vinnovera",
            location: "",
            summary: "Robotkodarn: a React, Redux, and Node platform that introduced programming through Arduino robots in Swedish schools, built with a KYH team. Arduino code was compiled in the browser and sent to the robot over USB through a Chrome app.",
            current: false,
        },
    ],
    education: &[
        Education {
            period: "2016-2018",
            school: "KYH",
            programme: "Advanced Higher Vocational Education Diploma, Front End Developer",
            summary: "400 HVE credits with placement and a final project. Diploma awarded 18 June 2018.",
            projects: &["Robotkodarn", "Agile Board Game", "Den glada geten"],
        },
        Education {
            period: "2012-2015",
            school: "Cybergymnasiet",
            programme: "Technology Programme, Information and Media Technology",
            summary: "Higher education preparatory diploma, 2,500 credits. Programming, digital creation, graphic illustration, CAD, and animation.",
            projects: &[],
        },
    ],
    earlier_work: "Earlier: warehouse and logistics 2015-2017, at Autorekrytering (Euromaster, Älvsjö) and Storesupport (Dagab, Jordbro).",
};

pub const UI: UiCopy = UiCopy {
    skip_to_content: "Skip to content",
    open_menu: "Open menu",
    close_menu: "Close menu",
    view_project: "View project",
    all_work: "All work",
    all_notes: "All notes",
    home: "Home",
    breadcrumb: "Breadcrumb",
    current_focus: "Current focus",
    contact_details: "Contact details",
    related_work: "Related work",
    previous_project: "Previous project",
    next_project: "Next project",
    project_navigation: "Project navigation",
    role: "Role",
    period: "Period",
    team: "Team",
    result: "Result",
    related_notes: "Related notes",
    focus_areas: "Focus areas",
    read_more: "Read more",
    deep_dives: "Deep dives",
    deep_dives_intro: "Two platforms carry most of the work: Rust for tools and services, WordPress for client sites.",
    project_at_a_glance: "At a glance",
    screenshots_heading: "Responsive screenshots",
    screenshots_intro: "The same page at desktop, tablet, and mobile widths.",
    screenshot_label: "Screenshot",
    open_screenshot: "Open full size",
    previous_project_screenshot: "Previous screenshot",
    next_project_screenshot: "Next screenshot",
    close_screenshot: "Close screenshot",
    device_desktop: "Desktop",
    device_tablet: "Tablet",
    device_mobile: "Mobile",
    not_found_title: "Page not found",
    not_found_body: "The page you were looking for does not exist.",
    problem: "The problem",
    solution: "What I did",
    highlights: "Details",
    links: "Links",
    filter_label: "Filter work",
    what_it_is: "What it is",
    what_it_handles: "What it handles",
    migration_heading: "A note on the migration",
    source: "Source",
    releases: "Releases",
    source_on_github: "Source on GitHub",
    daily_summary: "Most days: Rust, Docker, and a terminal.",
    shipping_devwp: "Shipping DevWP",
    devwp_screenshots: "DevWP screenshots",
    previous_screenshot: "Previous DevWP screenshot",
    next_screenshot: "Next DevWP screenshot",
    primary_nav: "Primary",
    mobile_nav: "Mobile",
    contact_consulting: "Consulting",
    contact_elsewhere: "Elsewhere",
    discuss_with_osolo: "Discuss a project with Osolo",
    support_on_kofi: "Support on Ko-fi",
    support_open_source: "This work is open source. If it helped you, you can buy me a coffee.",
    opens_in_new_tab: "opens in a new tab",
    experience: "Experience",
    education: "Education",
    present: "present",
    selected_projects: "Selected projects",
};

/// Every localized string and content collection the page renders. The two
/// builds share one component tree and select a `Locale` at startup.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Locale {
    pub lang: Lang,
    pub site: &'static Site,
    pub nav_links: &'static [NavLink],
    pub hero_ctas: &'static [Link],
    pub devwp_section: &'static SectionCopy,
    pub devwp: &'static Product,
    pub template: &'static Template,
    pub notes: &'static [Note],
    pub notes_section: &'static SectionCopy,
    pub groups_section: &'static SectionCopy,
    pub groups: &'static [Group],
    pub toolbox_section: &'static SectionCopy,
    pub technologies: &'static [Technology],
    pub projects_section: &'static SectionCopy,
    pub projects: &'static [Project],
    pub devwp_project: &'static Project,
    pub stack_section: &'static SectionCopy,
    pub stack_groups: &'static [StackGroup],
    pub connect_section: &'static SectionCopy,
    pub consulting: &'static Consulting,
    pub bio: &'static Bio,
    pub connect_links: &'static [ConnectLink],
    pub ui: &'static UiCopy,
}

/// English content, served at `trewhitt.au`.
pub const EN: Locale = Locale {
    lang: Lang::En,
    site: &SITE,
    nav_links: NAV_LINKS,
    hero_ctas: HERO_CTAS,
    devwp_section: &DEVWP_SECTION,
    devwp: &DEVWP,
    template: &TEMPLATE,
    notes: NOTES,
    notes_section: &NOTES_SECTION,
    groups_section: &GROUPS_SECTION,
    groups: GROUPS,
    toolbox_section: &TOOLBOX_SECTION,
    technologies: TECHNOLOGIES,
    projects_section: &PROJECTS_SECTION,
    projects: PROJECTS,
    devwp_project: &DEVWP_PROJECT,
    stack_section: &STACK_SECTION,
    stack_groups: STACK_GROUPS,
    connect_section: &CONNECT_SECTION,
    consulting: &CONSULTING,
    bio: &BIO,
    connect_links: CONNECT_LINKS,
    ui: &UI,
};
