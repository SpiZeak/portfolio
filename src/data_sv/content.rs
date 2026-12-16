//! Swedish copy for page chrome and the non-project sections.

use crate::data::{
    Bio, BioFact, ConnectLink, Consulting, Education, Experience, Group, GroupFact, Link, NavLink,
    Note, Product, Project, ProjectCategory, Screenshot, SectionCopy, Site, StackGroup, Technology,
    TechnologySection, Template, UiCopy,
};

pub const SITE: Site = Site {
    name: "Max Trewhitt",
    handle: "@SpiZeak",
    email: "max@trewhitt.se",
    role: "Medgrundare och teknisk chef",
    meta_title: "Max Trewhitt | Medgrundare och teknisk chef på Elezta",
    meta_description: "Max Trewhitt är medgrundare och teknisk chef på Elezta, bygger kundsajter på Osolo och skriver öppen källkod i Rust och Dioxus.",
    headline: "Jag bygger mjukvaran svenska elektriker litar på.",
    subheadline: "Jag heter Max. Jag leder tekniken på Elezta, bygger kundsajter på Osolo och skriver egna verktyg i Rust när jag inte kan låta bli. Oftast handlar det om webbplattformar, native appar och infrastrukturen som håller dem igång.",
    motto: "An idiot admires complexity, a genius admires simplicity.",
    motto_author: "Terry A. Davis",
    footer_note: "Max Trewhitt • Byggd med Dioxus.",
    github_url: "https://github.com/SpiZeak",
    kofi_url: "https://ko-fi.com/spizeak",
    website_url: "https://max.trewhitt.se",
    github_cta: "GitHub",
};

pub const NAV_LINKS: &[NavLink] = &[
    NavLink {
        label: "Arbete",
        href: "/work",
    },
    NavLink {
        label: "Verksamheter",
        href: "/ventures",
    },
    NavLink {
        label: "Verktygslådan",
        href: "/notes",
    },
    NavLink {
        label: "Om",
        href: "/about",
    },
    NavLink {
        label: "Kontakt",
        href: "/contact",
    },
];

pub const HERO_CTAS: &[Link] = &[
    Link {
        label: "Se DevWP",
        href: "/work/devwp",
    },
    Link {
        label: "Öppna verktygslådan",
        href: "/notes",
    },
];

pub const DEVWP_SECTION: SectionCopy = SectionCopy {
    id: "devwp",
    title: "DevWP",
    intro: "En lokal WordPress-hanterare byggd i Rust. Jag byggde den för att lokala WordPress-miljöer krävde för mycket handpåläggning.",
};

pub const DEVWP: Product = Product {
    name: "DevWP",
    description: "DevWP är en enda Rust-binär byggd med Dioxus. Den kommunicerar direkt med Docker Engine API, kör en gemensam stack med FrankenPHP, MariaDB, Redis och Mailpit och ger varje sajt egen Caddy-konfiguration, databas och webbrot.",
    migration_note: "Den första versionen var en Tauri-app med en React- och TypeScript-renderare. Nuvarande version är en enda Dioxus-binär. React-komponenterna blev RSX, IPC-lagret försvann och gränssnittet anropar Rust-funktioner direkt. Det svåraste var inte komponenterna, utan att flytta det gemensamma tillståndet till processglobala signaler så att Docker-loggströmmar och certifikattrådar kunde skriva till det säkert. Paketeringen flyttades till cargo-packager, så utgivningsflödet innehåller inte längre en Node-verktygskedja.",
    repo_url: "https://github.com/SpiZeak/DevWP",
    releases_url: "https://github.com/SpiZeak/DevWP/releases",
    release_line: "v0.17.0 · 36 utgåvor · MIT",
    screenshots: &[
        Screenshot {
            alt: "DevWP-appen med status för Docker-tjänsterna, sajtlistan och antal WordPress-uppdateringar per sajt.",
            caption: "DevWP 0.17.0: tjänstestatus, sajtlista och antal WordPress-uppdateringar.",
        },
        Screenshot {
            alt: "DevWP:s sajtdetalj med katalog, URL, git-aktivitet och uppdateringar av WordPress-kärnan.",
            caption: "Sajtdetalj: katalog, URL, git-aktivitet och uppdateringar av WordPress-kärnan.",
        },
    ],
    capabilities: &[
        "En enda Rust-binär med Dioxus-gränssnitt",
        "Docker Engine API via Bollard, utan Docker CLI",
        "FrankenPHP, MariaDB, Redis och Mailpit",
        "Egen Caddy-konfiguration, databas, WP-CLI och export/import per sajt",
        "WordPress-uppdateringar, git-status och aktivitet per sajt",
        "Frivilligt FrankenPHP-arbetarläge, Xdebug och multisite-stöd",
        "Sök, sortera och filtrera sajtlistan efter aktivitet och uppdateringar",
        "CLI och GUI i samma binär",
    ],
};

/// DevWP som arbetsitem. Fallstudien använder fortfarande `DEVWP` och
/// `DEVWP_SECTION`; den här posten låter arbetsindexet lista och filtrera den.
pub const DEVWP_PROJECT: Project = Project {
    slug: "devwp",
    title: "DevWP",
    subtitle: "En lokal WordPress-hanterare skriven i Rust",
    status: "Öppen källkod",
    role: "Skapare och underhållare",
    period: "Pågående",
    team: "Solo",
    result: "En enda Rust-binär ersätter de lokala skalskripten och Compose-filerna.",
    related_notes: &["devwp-migration", "devwp-shared-stack"],
    categories: &[ProjectCategory::RustSystems, ProjectCategory::OpenSource],
    summary: DEVWP.description,
    tags: &["Rust", "Dioxus", "Docker", "WordPress"],
    problem: "Lokala WordPress-miljöer krävde för mycket handpåläggning: containrar, databaser, Caddy-konfigurationer, WP-CLI, uppdateringar och portar per sajt.",
    solution: "DevWP kommunicerar direkt med Docker Engine API, kör en gemensam stack med FrankenPHP, MariaDB, Redis och Mailpit och ger varje sajt egen Caddy-konfiguration, databas och webbrot.",
    highlights: DEVWP.capabilities,
    links: &[
        Link {
            label: "Källkod",
            href: DEVWP.repo_url,
        },
        Link {
            label: "Utgåvor",
            href: DEVWP.releases_url,
        },
    ],
};

pub const TEMPLATE: Template = Template {
    id: "template",
    name: "zola-tailwind",
    eyebrow: "Öppen källkod · MIT",
    title: "Varje Zola-sajt här börjar med samma mall.",
    description: "zola-tailwind är mallen jag klonar innan jag skriver en rad av en statisk sajt. Zola 0.22, Tailwind CSS v4, en blogg med taggar och paginering och en utvecklingsloop som bara kräver Docker, utan lokal Rust eller Node. Spira Botanik, Gasjakten och Gyllene Koppen började alla som en klon av den.",
    repo_url: "https://github.com/SpiZeak/zola-tailwind",
    repo_cta: "Använd mallen",
    quick_start: &[
        "git clone https://github.com/SpiZeak/zola-tailwind",
        "cd zola-tailwind",
        "docker compose up",
    ],
    terminal_note: "Zola och Tailwind laddar om vid sparning på http://localhost.",
    meta: "Ingen lokal Rust- eller Node-verktygskedja. MIT-licens.",
    built_with_label: "Sajter byggda med den",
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
        title: "Flytten av DevWP från Tauri till Dioxus",
        summary: "Hur DevWP flyttades från en Tauri- och React-stack till en enda Rust-binär med Dioxus RSX, direkta backendanrop och ett enklare utgivningsflöde.",
        published: "2026-12-11",
        updated: "2026-12-11",
        body: "Det gamla DevWP bestod av en Tauri-backend med en React- och TypeScript-renderare. Nuvarande version är en enda Rust-binär. React-komponenterna blev Dioxus RSX, IPC-lagret försvann och gränssnittet anropar backendfunktionerna direkt. Det svåra var inte komponenterna, utan att flytta det gemensamma tillståndet till processglobala signaler så att Docker-loggströmmar och certifikattrådar kunde skriva till det säkert. Paketeringen flyttades till cargo-packager, så utgivningsflödet innehåller inte längre en Node-verktygskedja.",
    },
    Note {
        id: "devwp-shared-stack",
        title: "Varför DevWP kör en gemensam stack",
        summary: "Varför DevWP kör en gemensam FrankenPHP-, MariaDB-, Redis- och Mailpit-stack för alla lokala sajter i stället för en full Compose-stack per sajt.",
        published: "2026-12-11",
        updated: "2026-12-11",
        body: "Varje sajt får egen Caddy-konfiguration, databas och webbrot, men DevWP startar inte en full Compose-stack per sajt. En FrankenPHP-container, en MariaDB-container, en Redis-container och en Mailpit-container körs för hela installationen. Det ger förutsägbar uppstartstid och minnesanvändning, och matchar hur det mesta lokala WordPress-arbetet faktiskt går till. Nackdelen är att en trasig gemensam tjänst påverkar alla sajter, så tjänstepanelen och hälsokontrollerna spelar roll.",
    },
    Note {
        id: "two-apps-one-origin",
        title: "Två appar, en origin",
        summary: "Hur Spira Botanik och Dioxus-appen Växtquizet delar en origin utan att dela runtime, och vad base_path bröt på vägen.",
        published: "2026-12-11",
        updated: "2026-12-11",
        body: "Spira Botanik och Växtquizet delar spirabotanik.se men inte runtime. Den statiska sajten äger rotcachen; Dioxus-appen ligger bakom en omvänd proxy under /quiz och levererar sin egen manifestfil, ikoner, service worker och lq-*-cachar. Root-workern hoppar uttryckligen över /quiz. Det svåra var base_path i Dioxus fullstack: server-fn-klienten tolkade /quiz som en fullständig URL och kraschade vid första anropet. En liten patch i en vendor-kopia var billigare och säkrare än att ge appen en egen domän.",
    },
    Note {
        id: "one-cms-three-models",
        title: "Samma CMS, tre redigeringsmodeller",
        summary: "Tre WordPress-byggen, tre redigeringsmodeller: ACF-block med Sage, fasta mallar med Underscores och fullständig sajtredigering med Ona och WPML.",
        published: "2026-12-11",
        updated: "2026-12-11",
        body: "Fågelskyddsgruppen, Sveriges Tamfågelförening och Ninjatay kör alla WordPress, men de behöver olika redigeringsmodeller. Fågelskyddsgruppen är ett Sage 10- och Acorn-tema där redaktörerna bygger sidor av ACF-block (hero, text, parallax, galleri, tjänster, länkar, formulär, kontakter) med en Tjänster-posttyp bakom. Sveriges Tamfågelförening är ett Underscores-tema med fasta sidmallar, ACF-fältgrupper och anpassade posttyper för artiklar, fågelträffar och arter. Ninjatay är ett Ona-barnterna för fullständig sajtredigering: layouten ligger i blockmallar och globala stilar, och WPML håller de svenska och engelska sidorna i takt. Den första ger flexibel siduppbyggnad, den andra håller en långvarig föreningssajt förutsägbar och den tredje ger ett litet företag en redaktörsvänlig sajt med nästan ingen anpassad PHP.",
    },
    Note {
        id: "print-without-slicer",
        title: "Att prissätta en utskrift utan slicer",
        summary: "Hur Maxade Prints uppskattar vikt och tid från meshvolym och ytarea, och när appen använder exakta slice-data från 3MF i stället.",
        published: "2026-12-11",
        updated: "2026-12-11",
        body: "Maxade Prints uppskattar vikten från meshvolym och ytarea med samma skal-, skinn- och infill-modell som en slicer. En riktig slice från MakerWorld på 156 g och 306 minuter gav en offert på 162 g och 333 minuter, tillräckligt nära för att prissätta. När en 3MF innehåller slice_info.config använder appen de exakta grammen och minuterna i stället. Det spelar roll att parsningen förstår strukturen: MakerWorld-exporter med flera plattor tappade upp till tre gånger så mycket geometri innan komponenter och byggtransformer togs hänsyn till.",
    },
    Note {
        id: "prices-without-browser",
        title: "Att skrapa priser utan webbläsare",
        summary: "Hur Gasjakten skrapar 15 leverantörssidor utan webbläsare, delar en Rust-kärna mellan Worker och Axum och verifierar avvikelser.",
        published: "2026-12-11",
        updated: "2026-12-11",
        body: "Gasjakten skrapar 15 leverantörssidor som inte delar något format. Skrapningsmodulerna ligger bakom en HttpClient-trait i en delad kärncrate, så samma kod körs i en Cloudflare Worker och en lokal Axum-server. Workern skriver till D1 en gång i timmen; API:t exponerar historik, trender och statistik, och en verifieringsomgång flaggar avvikelser innan de når kartan. Alla källor körs samtidigt, och en trasig selektor registrerar ett fel i stället för att avbryta körningen.",
    },
    Note {
        id: "elezta-three-surfaces",
        title: "En produkt, tre ytor",
        summary: "Hur Elezta-appen, adminpanelen och marknadssajten delar ett Supabase-schema och en auth-modell utan att leverantörshemligheter når klienten.",
        published: "2026-12-11",
        updated: "2026-12-11",
        body: "Elezta är en produkt på tre ytor: appen för kontor och fält, den interna adminpanelen och den publika marknadssajten. De delar ett Supabase-projekt, ett Postgres-schema och en auth-modell. Appen äger schemat, admin använder samma tabeller och edge-funktioner, och marknadssajten ligger kvar på Cloudflare Pages. Varje extern leverantör (Fortnox, Stripe, MCP) anropas från en edge-funktion, så ingen leverantörshemlighet når webbläsaren. Det svåra är inte uppdelningen, utan att hålla kopiorna ärliga: delade hjälpare och migreringar kan glida isär när de bor i två repon. Riktningen är ett gemensamt paket plus CI-kontroller som jämför speglade filer före deploy.",
    },
    Note {
        id: "sketch-mcp-rust-rewrite",
        title: "Att läsa Sketch-filer utan Sketch",
        summary: "Hur Sketch MCP Server avkodar stora Sketch-dokument tolerant, håller skrymmande JSON lat och renderar dem med resvg.",
        published: "2026-12-16",
        updated: "2026-12-16",
        body: "Sketch MCP Server började som en MCP-server i TypeScript som packade upp varje fil i ett .sketch-arkiv till /tmp och parsade JSON för hand. Version 2 är en Rust-omskrivning på rmcp, resvg och HarfRust. Lagerträdet avkodas till typade structar, men fält som style, attributedString, points och overrides ligger kvar som rå JSON tills ett verktyg frågar efter dem, så ett dokument med 26 000 lager och 74 MB JSON laddas på cirka 190 ms med 84 MiB toppminne, mot 255 till 427 ms och 405 till 465 MiB i den gamla servern. Avkodningen är medvetet tolerant: ett värde av fel typ faller tillbaka till sitt standardvärde och en oläsbar sida hoppas över, så ett udda värde från en plugin kan inte göra hela filen oläsbar. PNG-utdata ritas med resvg, med text formad av HarfRust så att radbrytning och stacklayout tar hänsyn till kerning och ligaturer; allt renderaren approximerar listas som en varning i resultatets metadata. Frames klipper sitt innehåll som standard, precis som i Sketch, och getNodeCss skriver overflow: hidden för dem. Testfixturen är skriven på engelska och är cirka 3,5 MB, ned från 75 MB, så CI förblir snabb.",
    },
];

pub const NOTES_SECTION: SectionCopy = SectionCopy {
    id: "notes",
    title: "Anteckningar",
    intro: "Korta tekniska texter om Rust, Dioxus, WordPress, Docker och avvägningarna bakom projekten på den här sajten.",
};

pub const TOOLBOX_SECTION: SectionCopy = SectionCopy {
    id: "toolbox",
    title: "Verktygslådan",
    intro:
        "Verktygen och språken jag använder mest, grupperade efter var de hör hemma, plus fördjupningarna och texterna bakom besluten.",
};

pub const GROUPS_SECTION: SectionCopy = SectionCopy {
    id: "ventures",
    title: "Verksamheter",
    intro: "Elezta är produktbolaget jag var med och grundade. Osolo är konsultverksamheten där jag tar kunduppdrag. Båda vilar på samma tekniska grund.",
};

pub const GROUPS: &[Group] = &[
    Group {
        name: "Elezta",
        role: "Medgrundare och teknisk chef",
        summary: "Offerter, arbetsorder, leverantörskataloger och Swish/Stripe-fakturering för elentreprenörer.",
        description: "Jag leder tekniken över hela produkten: appen för kontor och fält, den interna adminpanelen och den publika marknadssajten. De tre ytorna delar ett Supabase-projekt, ett Postgres-schema och en auth-modell. Varje extern leverantör anropas från en edge-funktion, så ingen leverantörshemlighet når webbläsaren.",
        facts: &[
            GroupFact {
                label: "Roll",
                value: "Medgrundare och teknisk chef",
            },
            GroupFact {
                label: "Status",
                value: "I produktion",
            },
            GroupFact {
                label: "Ytor",
                value: "App, admin, marknadssajt",
            },
            GroupFact {
                label: "Stack",
                value: "React, Supabase, Cloudflare",
            },
        ],
        focus: &[
            "Offerter och fakturering med leverantörsprislistor, ROT och grön teknik",
            "Digital egenkontroll med nio lagkapitel och revisionshistorik",
            "EleztaCAD med symboler, lager, DXF-export och revisionsmoln",
            "Fortnox-redovisning och MCP-baserad AI-åtkomst inom bolagets behörigheter",
        ],
        related: &[
            Link {
                label: "Elezta som fallstudie",
                href: "/work/elezta",
            },
            Link {
                label: "En produkt, tre ytor",
                href: "/notes/elezta-three-surfaces",
            },
        ],
        links: &[
            Link {
                label: "Marknadssajt",
                href: "https://elezta.se",
            },
            Link {
                label: "SaaS-app",
                href: "https://app.elezta.se",
            },
        ],
    },
    Group {
        name: "Osolo",
        role: "Fullstack-webbutvecklare & konsult",
        summary: "Fullstackkonsult inom WordPress med höga besöksvolymer, WooCommerce, medlemsplattformar och native appar för iOS och Android.",
        description: "Allt konsult- och kontraktsarbete går via Osolo, en webbyrå i Stockholm och Örebro. Jag arbetar som fullstack-webbutvecklare med WordPress, WooCommerce, medlemsplattformar, stora multisite-nätverk och native appar för iOS och Android, oftast på sajter med höga besöksvolymer och redaktionella team som publicerar varje dag. Mobilarbetet omfattar flera medlemsvarumärken som delar en React Native-kodbas.",
        facts: &[
            GroupFact {
                label: "Roll",
                value: "Fullstack-webbutvecklare",
            },
            GroupFact {
                label: "Bas",
                value: "Stockholm och Örebro",
            },
            GroupFact {
                label: "Fokus",
                value: "WordPress, WooCommerce och React Native",
            },
            GroupFact {
                label: "Kontakt",
                value: "info@osolo.se",
            },
        ],
        focus: &[
            "Bedrock- och Sage-plattformar med Composer-hanterade utgåvor",
            "Ett multisite-nätverk med över 600 sajter under en release-modell",
            "WooCommerce och medlemssajter med höga besöksvolymer",
            "React Native-appar för iOS och Android från en delad kodbas",
            "Pushnotiser, kraschrapportering och butiksutgåvor för flera medlemsvarumärken",
            "Full site editing och WPML för tvåspråkiga sajter",
        ],
        related: &[
            Link {
                label: "Enterprise WordPress-plattformar",
                href: "/work/enterprise-wordpress",
            },
            Link {
                label: "Allt arbete",
                href: "/work",
            },
        ],
        links: &[
            Link {
                label: "osolo.se",
                href: "https://osolo.se",
            },
            Link {
                label: "Kontakt",
                href: "https://osolo.se/kontakt/",
            },
        ],
    },
];

pub const STACK_SECTION: SectionCopy = SectionCopy {
    id: "stack",
    title: "Verktyg och språk",
    intro: "Inte en komplett lista, och ingen rangordning. Bara det som ligger närmast till hands när jag bygger.",
};

pub const STACK_GROUPS: &[StackGroup] = &[
    StackGroup {
        label: "Språk",
        description: "Rust är standard. TypeScript, JavaScript och PHP följer projektet, och SQL och Zsh dyker upp där de är rätt verktyg.",
        items: &["Rust", "TypeScript", "JavaScript", "PHP", "SQL", "Zsh"],
    },
    StackGroup {
        label: "Webb & produkt",
        description: "React och TypeScript bär det mesta av produktgränssnitten, och Dioxus täcker Rust-gränssnitt, inklusive skrivbordet: Vite och React Router för appen, Next.js för serverrenderade sidor, PWA för installerbar webb och Tailwind för gränssnittet.",
        items: &[
            "React",
            "Dioxus",
            "React Router",
            "Vite",
            "Next.js",
            "Zola",
            "Tailwind CSS",
            "Supabase",
            "PWA",
        ],
    },
    StackGroup {
        label: "AI",
        description: "Claude Code, Gemini, Kilo Code och Jcode är en del av min vardag. Fireworks AI och DeepSeek täcker hostad modellinferens, llama.cpp kör modeller lokalt, och MCP kopplar agenterna till verktygen och datan jag redan använder.",
        items: &[
            "Claude Code",
            "Gemini",
            "Kilo Code",
            "Jcode",
            "Fireworks AI",
            "DeepSeek",
            "llama.cpp",
            "MCP",
        ],
    },
    StackGroup {
        label: "Mobil",
        description: "React Native bär de delade iOS- och Android-apparna för flera medlemsvarumärken. Redux håller apptillståndet, Firebase sköter meddelanden, Sentry och Intercom täcker kraschar och support, och Xcode Cloud skeppar byggena.",
        items: &[
            "React Native",
            "Redux",
            "Firebase",
            "Sentry",
            "Intercom",
            "Xcode Cloud",
        ],
    },
    StackGroup {
        label: "WordPress & PHP",
        description: "Kundsajterna kör WordPress med Bedrock och Sage, samt WooCommerce för butiker. Laravel täcker PHP-applikationer utanför WordPress, och FrankenPHP och Caddy serverar båda lokalt.",
        items: &[
            "WordPress",
            "WooCommerce",
            "Laravel",
            "Roots Bedrock",
            "Sage",
        ],
    },
    StackGroup {
        label: "Data",
        description: "PostgreSQL och Supabase för produktdata, SQLite för lokala verktyg, MySQL och MariaDB för WordPress och Go-tjänster, D1 i kanten, Redis när en cache behövs och TablePlus för att titta in i vilken av dem som helst.",
        items: &[
            "PostgreSQL",
            "Supabase",
            "SQLite",
            "MySQL",
            "MariaDB",
            "Cloudflare D1",
            "Redis",
            "TablePlus",
        ],
    },
    StackGroup {
        label: "Runtime & infrastruktur",
        description: "Axum för långkörande Rust-tjänster, Cloudflare Workers och Pages för edge-arbete, Bun och Node för skript och servrar, och Docker med Caddy för driftsättning.",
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
        label: "Inbäddat",
        description: "Embassy och Ariel OS för Rust-firmware, probe-rs för flashning och felsökning, och ESP-IDF för C-projekt.",
        items: &[
            "Embassy",
            "Ariel OS",
            "probe-rs",
            "ESP-IDF",
        ],
    },
    StackGroup {
        label: "Verktyg",
        description: "De flesta dagar börjar i Ghostty och Helix: Cargo, clippy och rust-analyzer för Rust, DevWP, Composer och WP-CLI för WordPress, Biome och Playwright för TypeScript, Git för allt och EndeavourOS under allt.",
        items: &[
            "Cargo",
            "clippy",
            "rust-analyzer",
            "Ghostty",
            "Helix",
            "DevWP",
            "Composer",
            "WP-CLI",
            "Biome",
            "Playwright",
            "Git",
            "Linux (EndeavourOS)",
        ],
    },
];

pub const TECHNOLOGIES: &[Technology] = &[
    Technology {
        slug: "rust",
        name: "Rust",
        monogram: "R",
        eyebrow: "Språk",
        tagline: "Språket jag tar till när ett verktyg ska hålla.",
        intro: "Jag använder Rust för native verktyg, tjänster, WebAssembly och inbäddad firmware. Det är standardvalet när resultatet ska skeppas som en enda binär och fortsätta fungera utan en runtime att underhålla.",
        facts: &[
            GroupFact {
                label: "Roll",
                value: "Primärt språk",
            },
            GroupFact {
                label: "Används i",
                value: "DevWP, Gasjakten, Växtquizet, Elbil, Lumitide, Sketch MCP Server",
            },
            GroupFact {
                label: "Körs på",
                value: "Linux, Cloudflare Workers, nRF54L15",
            },
            GroupFact {
                label: "Verktyg",
                value: "cargo, clippy, rust-analyzer",
            },
        ],
        sections: &[
            TechnologySection {
                title: "Varför jag använder det",
                body: "Rust täcker hela vägen från kommandoradsverktyg till HTTP-tjänst till firmware. Ownership tar bort en klass av runtime-fel, uttömmande fel gör felvägar explicita och utgåvor är statiska binärer utan något att installera.",
                points: &[
                    "Ingen garbage collector och ingen runtime: en binär per verktyg",
                    "Ownership och uttömmande fel gör samtidighet och felvägar explicita",
                    "Cargo, clippy och rust-analyzer håller återkopplingen kort",
                    "Ett språk från CLI och webbtjänster till inbäddad firmware",
                ],
            },
            TechnologySection {
                title: "Hur jag använder det",
                body: "DevWP är en enda Rust-binär med Dioxus-gränssnitt. Gasjakten kör samma skrapkärna i en Cloudflare Worker och en Axum-server. Växtquizet och Maxade Prints är Dioxus fullstack-appar med SQLite, Elbil är Ariel OS-firmware på en nRF54L15, och Sketch MCP Server ger AI-verktyg åtkomst till Sketch-filer över MCP.",
                points: &[
                    "DevWP: Docker Engine API, Dioxus-gränssnitt och en binär för skrivbordet",
                    "Gasjakten: delade leverantörsskrapare i en Cloudflare Worker och en Axum-server",
                    "Växtquizet och Maxade Prints: Dioxus fullstack, SQLite och Axum",
                    "Elbil: async Rust på Ariel OS med Embassy och probe-rs",
                    "Sketch MCP Server: tolerant Sketch-parsning, 20 MCP-verktyg och resvg-rendering",
                ],
            },
            TechnologySection {
                title: "Varför andra använder det",
                body: "Rust har flyttat från systemprogrammering till webbläsare, molninfrastruktur, utvecklarverktyg och inbäddade enheter. Det väljs där korrekthet, minnesanvändning och förutsägbar latens spelar roll, och ekosystemet täcker nu webbtjänster, WebAssembly och firmware.",
                points: &[
                    "Operativsystem, webbläsare och infrastrukturkomponenter",
                    "Molntjänster och serverless-runtimes, inklusive Cloudflare Workers",
                    "Utvecklarverktyg som rust-analyzer och ripgrep",
                    "Inbäddad firmware via Embassy och liknande crates",
                ],
            },
            TechnologySection {
                title: "Var det passar mindre bra",
                body: "Rust är inte den kortaste vägen för ett litet skript eller en CMS-baserad sajt. Kompileringstider och ett strikt typsystem kostar, och ett team som mest redigerar innehåll kan röra sig snabbare i PHP eller TypeScript. Jag väljer fortfarande Rust när verktyget ska underhållas.",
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
            Link {
                label: "Sketch MCP Server",
                href: "/work/sketch-mcp-server",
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
        eyebrow: "Plattform",
        tagline: "Plattformen bakom det mesta av mitt kundarbete.",
        intro: "Jag bygger på WordPress när en sajt ska lämnas över till en redaktion, leva i många år och klara verklig trafik utan en egen adminpanel. Det är standardvalet för innehållstungt kundarbete.",
        facts: &[
            GroupFact {
                label: "Roll",
                value: "Kundplattform",
            },
            GroupFact {
                label: "Används i",
                value: "Fågelskyddsgruppen, Sveriges Tamfågelförening, Ninjatay, Enterprise WordPress",
            },
            GroupFact {
                label: "Stack",
                value: "Bedrock, Sage, ACF, WooCommerce, WPML",
            },
            GroupFact {
                label: "Runtime",
                value: "PHP, MySQL eller MariaDB",
            },
        ],
        sections: &[
            TechnologySection {
                title: "Varför jag använder det",
                body: "WordPress ger redaktörer ett välbekant gränssnitt, ett moget plugin-ekosystem och en server-side-runtime som är enkel att drifta. Det spelar roll för föreningar och företag som publicerar löpande och inte vill ha ett egenbyggt CMS.",
                points: &[
                    "Redaktörer kan publicera utan en utvecklare",
                    "Mogen drift, cachelagring och ett stort plugin-ekosystem",
                    "ACF och anpassade posttyper håller strukturerat innehåll i admin",
                    "WooCommerce och medlemsplugins täcker vanliga affärsbehov",
                ],
            },
            TechnologySection {
                title: "Hur jag använder det",
                body: "Jag bygger med Roots Bedrock och Sage där projektet tillåter: Composer-hanterade beroenden och ACF-block. Ett nätverk med över 600 sajter delar must-use-plugins och en release-väg. WPML håller tvåspråkiga sajter i takt, och WooCommerce och medlemsflöden täcker handel.",
                points: &[
                    "Roots Bedrock och Sage med Composer",
                    "ACF-block och anpassade posttyper för redaktörsstyrda sidor",
                    "Ett multisite-nätverk med över 600 sajter under en release-modell",
                    "WPML för svenska och engelska, plus WooCommerce och medlemsflöden",
                ],
            },
            TechnologySection {
                title: "Varför andra använder det",
                body: "WordPress driver en stor del av den publika webben eftersom det är öppen källkod, väl dokumenterat och stöds av webhotell och byråer överallt. Plugin-ekosystemet täcker handel, medlemskap, SEO och flerspråkig publicering, och REST-API:t gör det användbart som backend för en annan frontend.",
                points: &[
                    "Öppen källkod med ett stort ekosystem av byråer och webhotell",
                    "Teman, plugins och blockmönster för vanliga behov",
                    "REST-API och headless-uppsättningar när en annan frontend behövs",
                    "En stor grupp redaktörer och utvecklare som redan kan det",
                ],
            },
            TechnologySection {
                title: "Var det passar mindre bra",
                body: "WordPress passar dåligt när produkten behöver en egen datamodell, tät realtid eller prestandagarantier som plugin-stacken inte kan ge. För en SaaS-produkt skulle jag välja en typad applikationsstack; för en innehållssajt med redaktörer är WordPress oftast det billigare och mer hållbara valet.",
                points: &[],
            },
        ],
        related: &[
            Link {
                label: "Enterprise WordPress-plattformar",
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
                label: "Utvecklardokumentation",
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
    title: "Kontakt",
    intro: "Använder du DevWP eller undrar något om det jag byggt? Mejla mig direkt. Ska du starta ett projekt går det via Osolo.",
};

pub const CONNECT_LINKS: &[ConnectLink] = &[ConnectLink {
    label: "GitHub",
    href: "https://github.com/SpiZeak",
    handle: "@SpiZeak",
    description: "Öppen källkod, DevWP och bidrag uppströms.",
}];

pub const CONSULTING: Consulting = Consulting {
    name: "Osolo",
    role: "Webbyrå i Stockholm och Örebro",
    url: "https://osolo.se/kontakt/",
    email: "info@osolo.se",
    phone: "08-551 173 30",
    phone_href: "tel:+46855117330",
    summary: "Nya uppdrag och kontraktsarbete landar hos Osolo. Hör av dig dit så kopplar de in mig.",
};

pub const BIO: Bio = Bio {
    eyebrow: "Om",
    intro: "Jag bygger webbplattformar och native verktyg, mest i Rust, TypeScript, React och WordPress. Jag var med och grundade Elezta 2026 och leder tekniken där, och jag arbetar som fullstack-webbutvecklare på Osolo.",
    paragraphs: &[
        "På Osolo, en webbyrå i Stockholm och Örebro, jobbar jag som fullstack-webbutvecklare med WordPress, WooCommerce, medlemsplattformar, multisite-nätverk och React/Node-applikationer. Jag underhåller också native appar för iOS och Android i React Native för flera medlemsvarumärken, byggda från en delad kodbas. Jag trivs bäst i team där man kan lita på varandra och där gränssnittet får ta den tid det behöver.",
        "Jag bygger också egna verktyg. DevWP är det viktigaste: en lokal WordPress-hanterare skriven i Rust, med ett Dioxus-gränssnitt, Docker-tjänster och en enda binär som ersätter en hög med skalskript. Jag underhåller också zola-tailwind, Zola- och Tailwind-mallen bakom Zola-sajterna här.",
        "Jag föredrar små system med tydliga gränser. Det mesta av min stack är Rust, TypeScript, Docker, SQLite och Linux. Jag bryr mig om verktyg som håller sig ur vägen, sajter som laddar snabbt och infrastruktur som går att förstå för den som tar över den.",
        "Sajten är tvåspråkig: engelska på max.trewhitt.au och svenska på max.trewhitt.se. Anteckningarna är korta texter om beslut jag har behövt förklara mer än en gång.",
    ],
    facts: &[
        BioFact {
            label: "Fokus nu",
            value: "Elezta, DevWP, Osolo",
        },
        BioFact {
            label: "Arbetsgivare",
            value: "Osolo",
        },
        BioFact {
            label: "Språk",
            value: "Engelska, svenska",
        },
        BioFact {
            label: "Medborgarskap",
            value: "Australien, Sverige",
        },
        BioFact {
            label: "Öppen källkod",
            value: "@SpiZeak",
        },
    ],
    experience: &[
        Experience {
            period: "juli 2026-nu",
            role: "Medgrundare och teknisk chef",
            company: "Elezta",
            location: "",
            summary: "Medgrundare och teknisk chef för en plattform för svenska elentreprenörer, med offerter, arbetsorder, tidrapportering, fakturering, egenkontroll och CAD. Jag arbetar över appen, adminpanelen och den publika sajten.",
            current: true,
        },
        Experience {
            period: "maj 2018-nu",
            role: "Webbutvecklare",
            company: "Osolo Consultant Group AB",
            location: "Stockholm",
            summary: "Webbapplikationer och gränssnitt för kunder inom WordPress, WooCommerce, medlemsplattformar, multisite-nätverk, React, Node, PWA och React Native-appar för iOS och Android, levererade i agila tvärfunktionella team.",
            current: true,
        },
        Experience {
            period: "nov 2017-mars 2018",
            role: "WordPress-utvecklare, LIA",
            company: "Lightweb AB",
            location: "Stockholm",
            summary: "Egenutvecklade WordPress-teman och plugin, prestandaarbete, support och ett internt projekt under LIA.",
            current: false,
        },
        Experience {
            period: "apr-juni 2017",
            role: "Front-end-utvecklare, projekt",
            company: "Robotkodarn / Vinnovera",
            location: "",
            summary: "Robotkodarn: en React-, Redux- och Node-plattform som introducerade programmering med Arduino-robotar i svenska skolor, byggd med ett KYH-team. Arduino-koden kompilerades i webbläsaren och skickades till roboten över USB via en Chrome-app.",
            current: false,
        },
    ],
    education: &[
        Education {
            period: "2016-2018",
            school: "KYH",
            programme: "Kvalificerad yrkeshögskoleexamen, Front End Developer",
            summary: "400 YH-poäng med LIA och examensarbete. Examen 18 juni 2018.",
            projects: &["Robotkodarn", "Agile Board Game", "Den glada geten"],
        },
        Education {
            period: "2012-2015",
            school: "Cybergymnasiet",
            programme: "Teknikprogrammet, informations- och medieteknik",
            summary: "Högskoleförberedande examen, 2500 poäng. Programmering, digitalt skapande, grafisk illustration, CAD och animation.",
            projects: &[],
        },
    ],
    earlier_work: "Tidigare: lager och logistik 2015-2017, hos Autorekrytering (Euromaster, Älvsjö) och Storesupport (Dagab, Jordbro).",
};

pub const UI: UiCopy = UiCopy {
    skip_to_content: "Hoppa till innehållet",
    open_menu: "Öppna menyn",
    close_menu: "Stäng menyn",
    view_project: "Visa projekt",
    all_work: "Allt arbete",
    all_notes: "Alla anteckningar",
    home: "Hem",
    breadcrumb: "Brödsmulor",
    email: "E-post",
    related_work: "Relaterat arbete",
    previous_project: "Föregående projekt",
    next_project: "Nästa projekt",
    project_navigation: "Projektnavigering",
    role: "Roll",
    period: "Period",
    team: "Team",
    result: "Resultat",
    related_notes: "Relaterade anteckningar",
    focus_areas: "Fokusområden",
    read_more: "Läs mer",
    deep_dives: "Fördjupningar",
    deep_dives_intro: "Två plattformar bär det mesta av arbetet: Rust för verktyg och tjänster, WordPress för kundsajter.",
    project_at_a_glance: "I korthet",
    screenshots_heading: "Responsiva skärmbilder",
    screenshots_intro: "Samma sida i dator-, surfplatte- och mobilbredd.",
    screenshot_label: "Skärmbild",
    open_screenshot: "Öppna i full storlek",
    previous_project_screenshot: "Föregående skärmbild",
    next_project_screenshot: "Nästa skärmbild",
    close_screenshot: "Stäng skärmbild",
    device_desktop: "Dator",
    device_tablet: "Surfplatta",
    device_mobile: "Mobil",
    not_found_title: "Sidan hittades inte",
    not_found_body: "Sidan du letade efter finns inte.",
    problem: "Problemet",
    solution: "Vad jag gjorde",
    highlights: "Detaljer",
    links: "Länkar",
    filter_label: "Filtrera arbete",
    what_it_is: "Vad det är",
    what_it_handles: "Vad det hanterar",
    migration_heading: "Om migreringen",
    source: "Källkod",
    releases: "Utgåvor",
    source_on_github: "Källkod på GitHub",
    daily_summary: "Oftast: Rust, Docker och en terminal.",
    shipping_devwp: "Arbetar på DevWP",
    devwp_screenshots: "DevWP-skärmbilder",
    previous_screenshot: "Föregående DevWP-skärmbild",
    next_screenshot: "Nästa DevWP-skärmbild",
    primary_nav: "Huvudnavigering",
    mobile_nav: "Mobilnavigering",
    footer_nav: "Sidfotsnavigering",
    contact_consulting: "Konsultverksamhet",
    contact_elsewhere: "Övrigt",
    discuss_with_osolo: "Kontakta Osolo",
    support_on_kofi: "Stöd på Ko-fi",
    support_open_source:
        "Det här arbetet är öppen källkod. Om det hjälpte dig kan du bjuda mig på en kaffe.",
    opens_in_new_tab: "öppnas i en ny flik",
    experience: "Erfarenhet",
    education: "Utbildning",
    present: "nu",
    selected_projects: "Utvalda projekt",
    language_coverage: "Språkfördelning",
};
