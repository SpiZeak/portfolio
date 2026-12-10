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
pub struct Screenshot {
    pub alt: &'static str,
    pub caption: &'static str,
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
    pub all_work: &'static str,
    pub back_home: &'static str,
    pub previous_project: &'static str,
    pub next_project: &'static str,
    pub project_navigation: &'static str,
    pub screenshots_heading: &'static str,
    pub screenshots_intro: &'static str,
    pub screenshot_label: &'static str,
    pub open_screenshot: &'static str,
    pub device_desktop: &'static str,
    pub device_tablet: &'static str,
    pub device_mobile: &'static str,
    pub not_found_title: &'static str,
    pub not_found_body: &'static str,
    pub problem: &'static str,
    pub solution: &'static str,
    pub highlights: &'static str,
    pub links: &'static str,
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
}

pub const SITE: Site = Site {
    name: "Max Trewhitt",
    handle: "@SpiZeak",
    role: "Founder & Principal Engineer",
    headline: "I build DevWP, a local WordPress manager written in Rust.",
    subheadline: "I'm Max Trewhitt. I lead engineering at Elezta, and Trewhitt is the alias I use for my own tools and writing. Most of my time goes into native tooling, public sites, and the infrastructure underneath both.",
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
pub const SITE_DOMAIN: &str = "trewhitt.au";
pub const ALTERNATE_DOMAIN: &str = "trewhitt.se";
pub const ALTERNATE_URL: &str = "https://trewhitt.se";
/// Label for the header language link, written in the alternate language.
pub const ALTERNATE_LABEL: &str = "Svenska";
/// Label for the header language link when the current page is Swedish.
pub const LANGUAGE_LABEL: &str = "English";

pub const NAV_LINKS: &[NavLink] = &[
    NavLink {
        label: "DevWP",
        href: "/#devwp",
    },
    NavLink {
        label: "Ventures & aliases",
        href: "/#ventures",
    },
    NavLink {
        label: "Work",
        href: "/work",
    },
    NavLink {
        label: "Notes",
        href: "/#notes",
    },
    NavLink {
        label: "Contact",
        href: "/#contact",
    },
];

pub const HERO_CTAS: &[Link] = &[
    Link {
        label: "See DevWP",
        href: "/#devwp",
    },
    Link {
        label: "Read the notes",
        href: "/#notes",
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

pub const NOTES: &[Note] = &[
    Note {
        title: "Moving DevWP from Tauri to Dioxus",
        body: "The old DevWP was a Tauri backend with a React and TypeScript renderer. The current version is one Rust binary. The React components became Dioxus RSX, the IPC layer disappeared, and the UI calls backend functions directly. The hard part was not the components. It was moving shared state into process-wide signals so Docker log streams and certificate threads could write to it safely. Packaging moved to cargo-packager, so the release path no longer includes a Node toolchain.",
    },
    Note {
        title: "Why DevWP runs one shared stack",
        body: "Each site gets its own Caddy config, database, and webroot, but DevWP does not start a full Compose stack per site. One FrankenPHP container, one MariaDB container, one Redis container, and one Mailpit container run for the whole install. That keeps startup and memory predictable, and it matches how most local WordPress work actually happens. The tradeoff is that a broken shared service affects every site, so the service panel and health checks matter.",
    },
    Note {
        title: "Two apps, one origin",
        body: "Spira Botanik and Växtquizet share spirabotanik.se but not a runtime. The static site owns the root cache; the Dioxus app is reverse-proxied under /quiz and ships its own manifest, icons, service worker, and lq-* caches. The root worker explicitly skips /quiz. The hard part was Dioxus fullstack's base_path: its server-fn client parsed the /quiz base path as a full URL and panicked on the first call. A small vendored patch was cheaper and safer than giving the app its own domain.",
    },
    Note {
        title: "Same CMS, three editing models",
        body: "Fågelskyddsgruppen, Sveriges Tamfågelförening, and Ninjatay all run WordPress, but they need different editing models. Fågelskyddsgruppen is a Sage 10 and Acorn theme where editors compose pages from ACF blocks (hero, text, parallax, gallery, services, links, form, contacts) backed by a Tjänster post type. Sveriges Tamfågelförening is an Underscores theme with fixed page templates, ACF field groups, and custom post types for articles, bird meetups, and species. Ninjatay is a full-site-editing Ona child theme: the layout lives in block templates and global styles, and WPML keeps the Swedish and English pages in step. The first favors flexible composition, the second keeps a long-running association site predictable, and the third gives a small business an editor-first site with almost no custom PHP.",
    },
    Note {
        title: "Quoting a print without a slicer",
        body: "Maxade Prints estimates weight from mesh volume and surface area using the same shell, skin, and infill model as a slicer. A real MakerWorld slice at 156 g and 306 minutes produced a 162 g and 333 minute quote, close enough for pricing. When a 3MF carries slice_info.config, the app uses the exact grams and minutes instead. Structure-aware parsing matters: multi-plate MakerWorld exports lost up to three times the geometry before components and build transforms were honored.",
    },
    Note {
        title: "Scraping prices without a browser",
        body: "Gasjakten scrapes 15 provider pages that share no format. The scrapers sit behind an HttpClient trait in a shared core crate, so the same code runs in a Cloudflare Worker and a local Axum server. The Worker writes D1 hourly; the API exposes history, trends, and stats, and a verification pass flags outliers before they reach the map. All sources run concurrently, and a failed selector records one failure instead of aborting the run.",
    },
];

pub const NOTES_SECTION: SectionCopy = SectionCopy {
    id: "notes",
    title: "Notes",
    intro: "Short write-ups on decisions I've had to explain more than once.",
};

pub const GROUPS_SECTION: SectionCopy = SectionCopy {
    id: "ventures",
    title: "Ventures & aliases",
    intro: "Elezta is the company and Osolo is the consultancy. Trewhitt is not a company. It is the alias I use to group my own tools, experiments, writing, and open-source work.",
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
        role: "Alias, not a company",
        summary: "The alias I use to group my own tools, experiments, writing, and open-source work. English at trewhitt.au and max.trewhitt.au; Swedish at trewhitt.se and max.trewhitt.se.",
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
    intro: "Live sites, open-source, and client work outside DevWP. The details include the parts I had to solve, not just the stack.",
};

pub const PROJECTS: &[Project] = &[
    Project {
        slug: "spira-botanik",
        title: "Spira Botanik",
        subtitle: "A Swedish plant library with an English edition",
        status: "Live",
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
        ],
    },
    Project {
        slug: "vaxtquizet",
        title: "Växtquizet",
        subtitle: "Quaestio, a Rust quiz app at spirabotanik.se/quiz",
        status: "Live",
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
        ],
    },
    Project {
        slug: "maxade-prints",
        title: "Maxade Prints",
        subtitle: "A self-service 3D printing portal at maxadeprints.se",
        status: "Live",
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
        ],
    },
    Project {
        slug: "fagelskyddsgruppen",
        title: "Fågelskyddsgruppen",
        subtitle: "A bird-control service site for property owners",
        status: "Client",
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
        categories: &[
            ProjectCategory::ClientWork,
            ProjectCategory::WebTooling,
            ProjectCategory::OpenSource,
        ],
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
        items: &[
            "Zola",
            "Tailwind CSS",
            "WordPress",
            "Roots Sage",
            "FrankenPHP",
        ],
    },
    StackGroup {
        label: "Data",
        items: &["SQLite", "Cloudflare D1", "MariaDB", "Redis"],
    },
    StackGroup {
        label: "Runtime",
        items: &["Axum", "Cloudflare Workers", "TypeScript"],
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
    view_project: "View project",
    all_work: "All work",
    back_home: "Back to home",
    previous_project: "Previous project",
    next_project: "Next project",
    project_navigation: "Project navigation",
    screenshots_heading: "Responsive screenshots",
    screenshots_intro: "The same page at desktop, tablet, and mobile widths.",
    screenshot_label: "Screenshot",
    open_screenshot: "Open full size",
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
    pub notes: &'static [Note],
    pub notes_section: &'static SectionCopy,
    pub groups_section: &'static SectionCopy,
    pub groups: &'static [Group],
    pub projects_section: &'static SectionCopy,
    pub projects: &'static [Project],
    pub stack_section: &'static SectionCopy,
    pub stack_groups: &'static [StackGroup],
    pub connect_section: &'static SectionCopy,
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
    notes: NOTES,
    notes_section: &NOTES_SECTION,
    groups_section: &GROUPS_SECTION,
    groups: GROUPS,
    projects_section: &PROJECTS_SECTION,
    projects: PROJECTS,
    stack_section: &STACK_SECTION,
    stack_groups: STACK_GROUPS,
    connect_section: &CONNECT_SECTION,
    connect_links: CONNECT_LINKS,
    ui: &UI,
};
