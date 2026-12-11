//! Swedish copy for page chrome and the non-project sections.

use crate::data::{
    ConnectLink, Group, Link, NavLink, Note, Product, Screenshot, SectionCopy, Site, StackGroup,
    Template, UiCopy,
};

pub const SITE: Site = Site {
    name: "Max Trewhitt",
    handle: "@SpiZeak",
    role: "Grundare & chefsingenjör",
    headline: "Jag bygger DevWP, en lokal WordPress-hanterare i Rust.",
    subheadline: "Jag heter Max Trewhitt, medgrundare med ansvar för tekniken på Elezta. Trewhitt är aliaset jag använder för mina egna verktyg och texter. Det mesta av min tid går till native verktyg, publika sajter och infrastrukturen bakom dem.",
    motto: "An idiot admires complexity, a genius admires simplicity.",
    motto_author: "Terry A. Davis",
    footer_note: "Max Trewhitt • Byggd med Dioxus.",
    github_url: "https://github.com/SpiZeak",
    website_url: "https://trewhitt.se",
    github_cta: "GitHub",
};

pub const NAV_LINKS: &[NavLink] = &[
    NavLink {
        label: "DevWP",
        href: "/#devwp",
    },
    NavLink {
        label: "Bolag & alias",
        href: "/#ventures",
    },
    NavLink {
        label: "Arbete",
        href: "/work",
    },
    NavLink {
        label: "Anteckningar",
        href: "/#notes",
    },
    NavLink {
        label: "Kontakt",
        href: "/#contact",
    },
];

pub const HERO_CTAS: &[Link] = &[
    Link {
        label: "Se DevWP",
        href: "/#devwp",
    },
    Link {
        label: "Läs anteckningarna",
        href: "/#notes",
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
    release_line: "v0.16.0 · 34 utgåvor · MIT",
    screenshots: &[
        Screenshot {
            alt: "DevWP-appen med status för Docker-tjänsterna, sajtlistan och antal WordPress-uppdateringar per sajt.",
            caption: "DevWP 0.16.0: tjänstestatus, sajtlista och antal WordPress-uppdateringar.",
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
        "CLI och GUI i samma binär",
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
        body: "Det gamla DevWP bestod av en Tauri-backend med en React- och TypeScript-renderare. Nuvarande version är en enda Rust-binär. React-komponenterna blev Dioxus RSX, IPC-lagret försvann och gränssnittet anropar backendfunktionerna direkt. Det svåra var inte komponenterna, utan att flytta det gemensamma tillståndet till processglobala signaler så att Docker-loggströmmar och certifikattrådar kunde skriva till det säkert. Paketeringen flyttades till cargo-packager, så utgivningsflödet innehåller inte längre en Node-verktygskedja.",
    },
    Note {
        id: "devwp-shared-stack",
        title: "Varför DevWP kör en gemensam stack",
        body: "Varje sajt får egen Caddy-konfiguration, databas och webbrot, men DevWP startar inte en full Compose-stack per sajt. En FrankenPHP-container, en MariaDB-container, en Redis-container och en Mailpit-container körs för hela installationen. Det ger förutsägbar uppstartstid och minnesanvändning, och matchar hur det mesta lokala WordPress-arbetet faktiskt går till. Nackdelen är att en trasig gemensam tjänst påverkar alla sajter, så tjänstepanelen och hälsokontrollerna spelar roll.",
    },
    Note {
        id: "two-apps-one-origin",
        title: "Två appar, en origin",
        body: "Spira Botanik och Växtquizet delar spirabotanik.se men inte runtime. Den statiska sajten äger rotcachen; Dioxus-appen ligger bakom en omvänd proxy under /quiz och levererar sin egen manifestfil, ikoner, service worker och lq-*-cachar. Root-workern hoppar uttryckligen över /quiz. Det svåra var base_path i Dioxus fullstack: server-fn-klienten tolkade /quiz som en fullständig URL och kraschade vid första anropet. En liten patch i en vendor-kopia var billigare och säkrare än att ge appen en egen domän.",
    },
    Note {
        id: "one-cms-three-models",
        title: "Samma CMS, tre redigeringsmodeller",
        body: "Fågelskyddsgruppen, Sveriges Tamfågelförening och Ninjatay kör alla WordPress, men de behöver olika redigeringsmodeller. Fågelskyddsgruppen är ett Sage 10- och Acorn-tema där redaktörerna bygger sidor av ACF-block (hero, text, parallax, galleri, tjänster, länkar, formulär, kontakter) med en Tjänster-posttyp bakom. Sveriges Tamfågelförening är ett Underscores-tema med fasta sidmallar, ACF-fältgrupper och anpassade posttyper för artiklar, fågelträffar och arter. Ninjatay är ett Ona-barnterna för fullständig sajtredigering: layouten ligger i blockmallar och globala stilar, och WPML håller de svenska och engelska sidorna i takt. Den första ger flexibel siduppbyggnad, den andra håller en långvarig föreningssajt förutsägbar och den tredje ger ett litet företag en redaktörsvänlig sajt med nästan ingen anpassad PHP.",
    },
    Note {
        id: "print-without-slicer",
        title: "Att prissätta en utskrift utan slicer",
        body: "Maxade Prints uppskattar vikten från meshvolym och ytarea med samma skal-, skinn- och infill-modell som en slicer. En riktig slice från MakerWorld på 156 g och 306 minuter gav en offert på 162 g och 333 minuter, tillräckligt nära för att prissätta. När en 3MF innehåller slice_info.config använder appen de exakta grammen och minuterna i stället. Det spelar roll att parsningen förstår strukturen: MakerWorld-exporter med flera plattor tappade upp till tre gånger så mycket geometri innan komponenter och byggtransformer togs hänsyn till.",
    },
    Note {
        id: "prices-without-browser",
        title: "Att skrapa priser utan webbläsare",
        body: "Gasjakten skrapar 15 leverantörssidor som inte delar något format. Skrapningsmodulerna ligger bakom en HttpClient-trait i en delad kärncrate, så samma kod körs i en Cloudflare Worker och en lokal Axum-server. Workern skriver till D1 en gång i timmen; API:t exponerar historik, trender och statistik, och en verifieringsomgång flaggar avvikelser innan de når kartan. Alla källor körs samtidigt, och en trasig selektor registrerar ett fel i stället för att avbryta körningen.",
    },
    Note {
        id: "elezta-three-surfaces",
        title: "En produkt, tre ytor",
        body: "Elezta är en produkt på tre ytor: appen för kontor och fält, den interna adminpanelen och den publika marknadssajten. De delar ett Supabase-projekt, ett Postgres-schema och en auth-modell. Appen äger schemat, admin använder samma tabeller och edge-funktioner, och marknadssajten ligger kvar på Cloudflare Pages. Varje extern leverantör (Fortnox, Stripe, MCP) anropas från en edge-funktion, så ingen leverantörshemlighet når webbläsaren. Det svåra är inte uppdelningen, utan att hålla kopiorna ärliga: delade hjälpare och migreringar kan glida isär när de bor i två repon. Riktningen är ett gemensamt paket plus CI-kontroller som jämför speglade filer före deploy.",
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
    intro: "Elezta är bolaget och Osolo är konsultverksamheten. Trewhitt är inget bolag, utan det alias jag använder för att samla mina egna verktyg, experiment, texter och öppen källkod.",
};

pub const GROUPS: &[Group] = &[
    Group {
        name: "Elezta",
        role: "Medgrundare & chefsingenjör",
        summary: "Offerter, arbetsorder, leverantörskataloger och Swish/Stripe-fakturering för elentreprenörer.",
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
        summary: "Aliaset jag använder för mina egna verktyg, experiment, texter och öppen källkod. Engelska på trewhitt.au och max.trewhitt.au, svenska på trewhitt.se och max.trewhitt.se.",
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
        summary: "Seniorkonsult inom WordPress med höga besöksvolymer, WooCommerce, medlemsplattformar och stora multisite-nätverk.",
        links: &[],
    },
];

pub const STACK_SECTION: SectionCopy = SectionCopy {
    id: "stack",
    title: "Det jag faktiskt använder",
    intro:
        "Verktygen jag tar till som standard. Ingen fullständig inventering och ingen rangordning.",
};

pub const STACK_GROUPS: &[StackGroup] = &[
    StackGroup {
        label: "Dagligt",
        items: &["Rust", "Dioxus", "DevWP", "Docker", "Linux (EndeavourOS)"],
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
    intro: "För konsultuppdrag, samarbeten eller frågor om DevWP är det här de snabbaste vägarna.",
};

pub const CONNECT_LINKS: &[ConnectLink] = &[
    ConnectLink {
        label: "GitHub",
        href: "https://github.com/SpiZeak",
        handle: "@SpiZeak",
        description: "Öppen källkod, DevWP och bidrag uppströms.",
    },
    ConnectLink {
        label: "Webbplats",
        href: "https://trewhitt.au",
        handle: "trewhitt.au",
        description: "Den engelska Trewhitt-sajten. Finns också på max.trewhitt.au.",
    },
    ConnectLink {
        label: "Svenska",
        href: "https://trewhitt.se",
        handle: "trewhitt.se",
        description: "Den svenska versionen. Finns också på max.trewhitt.se.",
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
        description: "DevWP:s repo och utgåvor.",
    },
    ConnectLink {
        label: "zola-tailwind",
        href: "https://github.com/SpiZeak/zola-tailwind",
        handle: "SpiZeak/zola-tailwind",
        description: "Zola- och Tailwind-mallen bakom varje Zola-sajt här.",
    },
];

pub const UI: UiCopy = UiCopy {
    skip_to_content: "Hoppa till innehållet",
    open_menu: "Öppna menyn",
    close_menu: "Stäng menyn",
    view_project: "Visa projekt",
    all_work: "Allt arbete",
    back_home: "Tillbaka till startsidan",
    previous_project: "Föregående projekt",
    next_project: "Nästa projekt",
    project_navigation: "Projektnavigering",
    role: "Roll",
    period: "Period",
    team: "Team",
    result: "Resultat",
    related_notes: "Relaterade anteckningar",
    project_at_a_glance: "I korthet",
    screenshots_heading: "Responsiva skärmbilder",
    screenshots_intro: "Samma sida i dator-, surfplatte- och mobilbredd.",
    screenshot_label: "Skärmbild",
    open_screenshot: "Öppna i full storlek",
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
};
