//! Swedish copy for page chrome and the non-project sections.

use crate::data::{
    ConnectLink, Group, Link, NavLink, Note, Product, Screenshot, SectionCopy, Site, StackGroup,
    UiCopy,
};

pub const SITE: Site = Site {
    name: "Max Trewhitt",
    handle: "@SpiZeak",
    role: "Grundare & chefsingenjör",
    headline: "Jag bygger DevWP, en lokal WordPress-hanterare skriven i Rust.",
    subheadline: "Jag heter Max Trewhitt. Jag leder teknikarbetet på Elezta, och Trewhitt är det alias jag använder för mina egna verktyg och texter. Det mesta av min tid går till inbyggda verktyg, publika sajter och infrastrukturen under båda.",
    motto: "En dåre beundrar komplexitet, ett geni beundrar enkelhet.",
    motto_author: "Terry A. Davis",
    footer_note: "Max Trewhitt • Byggd med Dioxus.",
    github_url: "https://github.com/SpiZeak",
    website_url: "https://trewhitt.se",
    github_cta: "GitHub",
};

pub const NAV_LINKS: &[NavLink] = &[
    NavLink {
        label: "DevWP",
        href: "#devwp",
    },
    NavLink {
        label: "Bolag & alias",
        href: "#ventures",
    },
    NavLink {
        label: "Arbete",
        href: "#work",
    },
    NavLink {
        label: "Anteckningar",
        href: "#notes",
    },
    NavLink {
        label: "Kontakt",
        href: "#contact",
    },
];

pub const HERO_CTAS: &[Link] = &[
    Link {
        label: "Se DevWP",
        href: "#devwp",
    },
    Link {
        label: "Läs anteckningarna",
        href: "#notes",
    },
];

pub const DEVWP_SECTION: SectionCopy = SectionCopy {
    id: "devwp",
    title: "DevWP",
    intro: "En lokal WordPress-hanterare byggd i Rust. Jag började bygga den eftersom lokala WordPress-miljöer krävde för mycket handarbete.",
};

pub const DEVWP: Product = Product {
    name: "DevWP",
    description: "DevWP är en enda Rust-binär byggd med Dioxus. Den pratar direkt med Docker Engine API, kör en delad stack med FrankenPHP, MariaDB, Redis och Mailpit och ger varje sajt sin egen Caddy-konfiguration, databas och webbrot.",
    migration_note: "Den första versionen var en Tauri-app med en React- och TypeScript-renderare. Nuvarande version är en enda Dioxus-binär. React-komponenterna blev RSX, IPC-lagret försvann och gränssnittet anropar Rust-funktioner direkt. Det svåraste var att flytta delat tillstånd till processglobala signaler så att Docker-loggströmmar och certifikattrådar kunde skriva till det säkert. Paketeringen flyttades till cargo-packager, så releaseflödet innehåller inte längre en Node-verktygskedja.",
    repo_url: "https://github.com/SpiZeak/DevWP",
    releases_url: "https://github.com/SpiZeak/DevWP/releases",
    release_line: "v0.16.0 · 34 utgåvor · MIT",
    screenshots: &[
        Screenshot {
            alt: "DevWP-skrivbordsappen som visar status för Docker-tjänster, en sajtlista och antal WordPress-uppdateringar per sajt.",
            caption: "DevWP 0.16.0: tjänstestatus, sajtlista och antal WordPress-uppdateringar.",
        },
        Screenshot {
            alt: "DevWP:s sajtdetaljvy som visar katalog, URL, git-aktivitet och WordPress-kärnuppdateringar.",
            caption: "Sajtdetalj: katalog, URL, git-aktivitet och WordPress-kärnuppdateringar.",
        },
    ],
    capabilities: &[
        "En enda Rust-binär med Dioxus-gränssnitt",
        "Docker Engine API via Bollard, ingen Docker CLI",
        "FrankenPHP, MariaDB, Redis och Mailpit",
        "Caddy-konfiguration, databas, WP-CLI och export/import per sajt",
        "WordPress-uppdateringar, git-status och aktivitet per sajt",
        "CLI och GUI från samma binär",
    ],
};

pub const NOTES: &[Note] = &[
    Note {
        title: "Flytten av DevWP från Tauri till Dioxus",
        body: "Det gamla DevWP var en Tauri-backend med en React- och TypeScript-renderare. Nuvarande version är en enda Rust-binär. React-komponenterna blev Dioxus RSX, IPC-lagret försvann och gränssnittet anropar backendfunktioner direkt. Det svåra var inte komponenterna. Det var att flytta delat tillstånd till processglobala signaler så att Docker-loggströmmar och certifikattrådar kunde skriva till det säkert. Paketeringen flyttades till cargo-packager, så releaseflödet innehåller inte längre en Node-verktygskedja.",
    },
    Note {
        title: "Varför DevWP kör en delad stack",
        body: "Varje sajt får sin egen Caddy-konfiguration, databas och webbrot, men DevWP startar inte en full Compose-stack per sajt. En FrankenPHP-container, en MariaDB-container, en Redis-container och en Mailpit-container körs för hela installationen. Det gör uppstartstid och minnesanvändning förutsägbar och matchar hur det mesta lokala WordPress-arbetet faktiskt går till. Avvägningen är att en trasig delad tjänst påverkar alla sajter, så tjänstepanelen och hälsokontrollerna spelar roll.",
    },
    Note {
        title: "Två appar, en origin",
        body: "Spira Botanik och Växtquizet delar spirabotanik.se men inte en runtime. Den statiska sajten äger rotcachen; Dioxus-appen ligger bakom en omvänd proxy under /quiz och levererar egen manifest, ikoner, service worker och lq-*-cachar. Rot-workern hoppar uttryckligen över /quiz. Det svåra var Dioxus fullstacks base_path: dess server-fn-klient tolkade /quiz-bassökvägen som en fullständig URL och kraschade vid första anropet. En liten vendor-patch var billigare och säkrare än att ge appen sin egen domän.",
    },
    Note {
        title: "Samma CMS, tre redigeringsmodeller",
        body: "Fågelskyddsgruppen, Sveriges Tamfågelförening och Ninjatay kör alla WordPress, men de behöver olika redigeringsmodeller. Fågelskyddsgruppen är ett Sage 10- och Acorn-tema där redaktörer bygger sidor av ACF-block (hero, text, parallax, galleri, tjänster, länkar, formulär, kontakter) med en Tjänster-posttyp bakom. Sveriges Tamfågelförening är ett Underscores-tema med fasta sidmallar, ACF-fältgrupper och anpassade posttyper för artiklar, fågelträffar och arter. Ninjatay är ett Ona-barnterna för fullständig sajtredigering: layouten ligger i blockmallar och globala stilar, och WPML håller de svenska och engelska sidorna i takt. Den första föredrar flexibel komposition, den andra håller en långlivad föreningssajt förutsägbar och den tredje ger ett litet företag en redaktörsförst-sajt med nästan ingen anpassad PHP.",
    },
    Note {
        title: "Att prissätta en utskrift utan en slicer",
        body: "Maxade Prints uppskattar vikt från meshvolym och ytarea med samma skal-, skinn- och infill-modell som en slicer. En verklig MakerWorld-slice på 156 g och 306 minuter gav en offert på 162 g och 333 minuter, tillräckligt nära för prissättning. När en 3MF innehåller slice_info.config använder appen de exakta grammen och minuterna i stället. Strukturmedveten parsning spelar roll: MakerWorld-exporter med flera plattor tappade upp till tre gånger geometrin innan komponenter och byggtransformer respekterades.",
    },
    Note {
        title: "Att skrapa priser utan en webbläsare",
        body: "Gasjakten skrapar 15 leverantörssidor som inte delar något format. Skraporna ligger bakom en HttpClient-trait i en delad kärncrate, så samma kod körs i en Cloudflare Worker och en lokal Axum-server. Workern skriver till D1 varje timme; API:t exponerar historik, trender och statistik, och en verifieringsomgång flaggar avvikelser innan de når kartan. Alla källor körs samtidigt, och en trasig selektor registrerar ett fel i stället för att avbryta körningen.",
    },
];

pub const NOTES_SECTION: SectionCopy = SectionCopy {
    id: "notes",
    title: "Anteckningar",
    intro: "Korta texter om beslut jag har behövt förklara mer än en gång.",
};

pub const GROUPS_SECTION: SectionCopy = SectionCopy {
    id: "ventures",
    title: "Bolag & alias",
    intro: "Elezta är bolaget och Osolo är konsultverksamheten. Trewhitt är inte ett bolag. Det är det alias jag använder för att samla mina egna verktyg, experiment, texter och öppen källkod.",
};

pub const GROUPS: &[Group] = &[
    Group {
        name: "Elezta",
        role: "Medgrundare & chefsingenjör",
        summary: "Offert, arbetsorder, leverantörskataloger och Swish/Stripe-fakturering för elentreprenörer.",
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
        name: "Trewhitt",
        role: "Alias, inte ett bolag",
        summary: "Aliaset jag använder för att samla mina egna verktyg, experiment, texter och öppen källkod. Engelska på trewhitt.au och max.trewhitt.au; svenska på trewhitt.se och max.trewhitt.se.",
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
        role: "Senior webbutvecklare & konsult",
        summary: "Seniorkonsultarbete med hög trafik på WordPress, WooCommerce, medlemsplattformar och stora multisite-nätverk.",
        links: &[],
    },
];

pub const STACK_SECTION: SectionCopy = SectionCopy {
    id: "stack",
    title: "Det jag faktiskt använder",
    intro: "Verktygen jag tar till som standard. Inte en fullständig inventering och ingen rangordning.",
};

pub const STACK_GROUPS: &[StackGroup] = &[
    StackGroup {
        label: "Dagligt",
        items: &["Rust", "Dioxus", "Docker", "Linux"],
    },
    StackGroup {
        label: "Webb",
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
        label: "Hårdvara",
        items: &["Embassy", "probe-rs"],
    },
];

pub const CONNECT_SECTION: SectionCopy = SectionCopy {
    id: "contact",
    title: "Kontakt",
    intro: "För konsultuppdrag, samarbete eller en fråga om DevWP är dessa de snabbaste vägarna.",
};

pub const CONNECT_LINKS: &[ConnectLink] = &[
    ConnectLink {
        label: "GitHub",
        href: "https://github.com/SpiZeak",
        handle: "@SpiZeak",
        description: "Öppen källkod, DevWP och uppströmsändringar.",
    },
    ConnectLink {
        label: "Webbplats",
        href: "https://trewhitt.au",
        handle: "trewhitt.au",
        description: "Den engelska Trewhitt-sajten. Även på max.trewhitt.au.",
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
        description: "Elezta marknadssajt.",
    },
    ConnectLink {
        label: "Elezta App",
        href: "https://app.elezta.se",
        handle: "app.elezta.se",
        description: "Elezta SaaS-applikation.",
    },
    ConnectLink {
        label: "DevWP",
        href: "https://github.com/SpiZeak/DevWP",
        handle: "SpiZeak/DevWP",
        description: "DevWP-repo och utgåvor.",
    },
];

pub const UI: UiCopy = UiCopy {
    skip_to_content: "Hoppa till innehållet",
    open_menu: "Öppna menyn",
    close_menu: "Stäng menyn",
    view_project: "Öppna projekt",
    close_dialog: "Stäng dialogen",
    problem: "Problemet",
    solution: "Vad jag gjorde",
    highlights: "Detaljer",
    links: "Länkar",
    filter_label: "Filtrera arbete",
    what_it_is: "Vad det är",
    what_it_handles: "Vad det hanterar",
    migration_heading: "En not om migreringen",
    source: "Källkod",
    releases: "Utgåvor",
    source_on_github: "Källkod på GitHub",
    daily_summary: "Oftast: Rust, Docker och en terminal.",
    shipping_devwp: "Bygger DevWP",
    devwp_screenshots: "DevWP-skärmbilder",
    previous_screenshot: "Föregående DevWP-skärmbild",
    next_screenshot: "Nästa DevWP-skärmbild",
    primary_nav: "Huvudnavigering",
    mobile_nav: "Mobilnavigering",
};
