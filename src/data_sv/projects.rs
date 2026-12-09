//! Swedish copy for the selected-work section.

use crate::data::{Link, Project, ProjectCategory, SectionCopy};

pub const PROJECTS_SECTION: SectionCopy = SectionCopy {
    id: "work",
    title: "Utvalt arbete",
    intro: "Aktiva sajter, öppen källkod och kundarbete utanför DevWP. Detaljerna innehåller delarna jag behövde lösa, inte bara stacken.",
};

pub const PROJECTS: &[Project] = &[
    Project {
        slug: "spira-botanik",
        title: "Spira Botanik",
        subtitle: "Ett svenskt växtbibliotek med en engelsk edition",
        status: "Live",
        categories: &[ProjectCategory::Sites, ProjectCategory::WebTooling],
        summary: "Ett svenskt växtbibliotek med en engelsk edition: 131 artprofiler, skötselguider, en växtväljare med fyra frågor och en jämförelselåda, levererat som en statisk Zola-sajt.",
        tags: &["Zola", "Tailwind CSS", "Tera", "PWA", "AVIF"],
        problem: "Ett växtbibliotek lever eller dör på bläddringshastighet och förtroende. Varje art behöver konsekvent skötseldata, de svenska och engelska utgåvorna måste hållas i takt, och sajten ska dessutom vara värd för en separat Rust-app under /quiz utan att de två service workrarna slåss om cachar.",
        solution: "Strukturerat Zola-innehåll driver typad frontmatter för ljus, vatten, luftfuktighet, svårighetsgrad, djursäkerhet och storlek. Tailwind och små vanilla-skript hanterar sökning, jämförelse och väljaren, medan en avgränsad service worker förcachar de publika sidorna och uttryckligen lämnar /quiz till dess egen app.",
        highlights: &[
            "131 svenska artprofiler och 71 engelska översättningar, plus sex skötselguider på båda språken",
            "Växtväljaren poängsätter krukväxtbiblioteket mot ljus, arbetsinsats, husdjur och placering",
            "Jämförelselådan rymmer upp till tre växter i localStorage; sökningen använder en svensk lunr-stemmer",
            "AVIF-bilder för hero-sektionen i flera bredder, med cache-first för tillgångar och network-first för sidor",
        ],
        links: &[
            Link {
                label: "spirabotanik.se",
                href: "https://spirabotanik.se",
            },
            Link {
                label: "Växtbibliotek",
                href: "https://spirabotanik.se/vaxter/",
            },
        ],
    },
    Project {
        slug: "vaxtquizet",
        title: "Växtquizet",
        subtitle: "Quaestio, en Rust-quizapp på spirabotanik.se/quiz",
        status: "Live",
        categories: &[ProjectCategory::Sites, ProjectCategory::RustSystems],
        summary: "En Dioxus fullstack-träningsapp för latinska växtnamn: 120 arter, betygsatta prov, standort-frågor med flerval, minnesövningar, historik och statistik.",
        tags: &["Rust", "Dioxus", "Axum", "SQLite", "PWA"],
        problem: "Att lära sig växtnamn kräver mer än en kortlista: betygsatta prov, upprepad träning och ett register över svaga arter. Appen måste dessutom ligga under /quiz på en sajt som redan äger origin-roten och sin egen service worker.",
        solution: "En enda Dioxus 0.7 fullstack-binär renderar klienten och serverfunktionerna, med SQLite för konton, försök och aktiva prov. Argon2 hashar lösenord, provsvar sparas automatiskt och appen levererar egen manifest, ikoner och service worker under /quiz.",
        highlights: &[
            "120 arter bland perenner, träd, buskar och vintergröna växter, med ledtrådar och minnesregler",
            "Provbetyg S–F, standort-flerval, övning, minne, historik och statistik",
            "Argon2-auth, no-store-svar från SSR och en vendor-fix för base_path i dioxus-fullstack",
            "Installerbar PWA med offlinestöd och egen lq-*-cachefamilj",
        ],
        links: &[
            Link {
                label: "spirabotanik.se/quiz",
                href: "https://spirabotanik.se/quiz",
            },
            Link {
                label: "Om appen",
                href: "https://spirabotanik.se/app/",
            },
        ],
    },
    Project {
        slug: "gasjakten",
        title: "Gasjakten",
        subtitle: "Prisuppföljning för fordonsgas och biogas i Sverige",
        status: "Live",
        categories: &[ProjectCategory::Sites, ProjectCategory::RustSystems],
        summary: "En pristracker för fordonsgas: en Rust-Cloudflare Worker skrapar 15 leverantörskällor varje timme till D1, och ett Zola-gränssnitt jämför stationer, historik och trender.",
        tags: &["Rust", "Cloudflare Workers", "D1", "Zola", "Leaflet"],
        problem: "Priser för fordonsgas och biogas är utspridda på kommunala sidor och leverantörssidor utan gemensamt format. En användbar jämförelse kräver normaliserade priser, stationskoordinater, historik och ett sätt att upptäcka en dålig skrapning innan den når kartan.",
        solution: "En delad Rust-kärna håller leverantörsskraporna bakom en HttpClient-trait, så samma kod körs i en Cloudflare Worker och en fristående Axum-server. Workern skriver till D1 på ett timschema; Pages Functions exponerar priser, trender, statistik och rapporter, och stationssidor renderar SVG-historikdiagram.",
        highlights: &[
            "15 leverantörsskrapor, ett timschema och D1-migreringar delade med en fristående Axum/SQLite-build",
            "Leaflet-karta med prissatta stationer och grå markörer för Energigas stationskatalog",
            "Avvikelseverifiering, skraphälsa och besöksrapporter med honeypot och minnesbaserad begränsning",
            "Svenskt och engelskt gränssnitt med sökning, typfilter, avståndssortering och kostnadskalkylator",
        ],
        links: &[
            Link {
                label: "gasjakten.se",
                href: "https://gasjakten.se",
            },
            Link {
                label: "Datakällor",
                href: "https://gasjakten.se/om-tjansten/data-och-kallor/",
            },
        ],
    },
    Project {
        slug: "maxade-prints",
        title: "Maxade Prints",
        subtitle: "En självbetjäningsportal för 3D-utskrift på maxadeprints.se",
        status: "Live",
        categories: &[ProjectCategory::Sites, ProjectCategory::RustSystems],
        summary: "En Dioxus fullstack-portal för en egen utskriftsfarm: ladda upp en STL eller 3MF, få en slicer-medveten offert, följ kön live och bläddra i ett bibliotek med utskrivna modeller.",
        tags: &["Rust", "Dioxus", "SQLite", "WebGL2", "Moonraker"],
        problem: "Att prissätta en utskrift för hand betyder att öppna en slicer, väga modellen och gissa kötiden. Kunderna måste sedan fråga efter status, och skrivarens verkliga tillstånd finns i Moonraker snarare än i butiken.",
        solution: "Offertmotorn uppskattar vikt från meshvolym och ytarea, läser exakta värden från 3MF-slicemetadata när sådana finns och prissätter material, kvalitet, infill, uppsättning och expressavgifter. Dioxus-serverfunktioner och SQLite sparar ordrar; en WebSocket skickar ändringar; Moonraker levererar live-status och köuppskattningar från skrivaren.",
        highlights: &[
            "Strukturmedveten STL/3MF-parsning, inklusive komponenter och byggtransformer, med en kalibrerad vikt/tid-modell",
            "Anpassad WebGL2-förhandsvisning av STL utan three.js, plus ett publikt bibliotek med tidigare utskrifter",
            "Adminkö med cookie-auth, redigerbara avgifter, Mailgun-ordermejl och live-status från Moonraker",
            "En enda Axum-binär och SQLite-databas, driftsatt i Docker med persistent /data",
        ],
        links: &[
            Link {
                label: "maxadeprints.se",
                href: "https://maxadeprints.se",
            },
            Link {
                label: "Modellbibliotek",
                href: "https://maxadeprints.se/bibliotek",
            },
        ],
    },
    Project {
        slug: "gyllene-koppen",
        title: "Gyllene Koppen",
        subtitle: "En kaffeguide och receptsamling på svenska",
        status: "Live",
        categories: &[ProjectCategory::Sites, ProjectCategory::WebTooling],
        summary: "En kompakt kaffereferens: espressodrycker, pour-over- och brygguider, var och en med malning, temperatur, ratio och utrustning i ett konsekvent receptformat.",
        tags: &["Zola", "Tailwind CSS", "Tera", "SEO"],
        problem: "Kafferecept ligger oftast begravda i långa artiklar, och siffrorna som spelar roll (dos, malning, temperatur, tid) formateras olika på varje sajt. En hembryggare behöver kunna jämföra metoder snabbt.",
        solution: "Zola-sektioner och typad frontmatter ger varje dryck och guide samma fält. Tera-partials renderar receptkorten och guidelänkarna, Tailwind hanterar den varma ljusa och mörka designen, och ett skript före målning applicerar det sparade temat utan blixt.",
        highlights: &[
            "Tio dryckprofiler inom espresso, pour-over och bryggkaffe",
            "Tre steg-för-steg-guider med utrustningslistor och ett konsekvent receptkort",
            "Mörkt och ljust tema med ett blixtfritt startskript och utan klientramverk",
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
        subtitle: "En tjänstesajt för fågelskydd för fastighetsägare",
        status: "Kund",
        categories: &[ProjectCategory::ClientWork, ProjectCategory::WebTooling],
        summary: "En svensk tjänstesajt för fågelskydd och förebyggande arbete: ett Sage 10-tema, strukturerade tjänstesidor, ACF-sidblock och formulär för offertförfrågningar.",
        tags: &["WordPress", "Roots Sage", "ACF", "Blade", "Bootstrap"],
        problem: "Ett tjänsteföretag behöver kunna publicera nya tjänster, gallerier och kontaktpersoner utan att layouten går sönder. Varje tjänstesida måste också vara tillräckligt konsekvent för att kunna jämföras och offereras.",
        solution: "Sajten kör ett Roots Sage 10-tema med Acorn och Blade-vyer. ACF-block täcker hero, text, parallax, galleri, tjänster, länkar, formulär och kontaktlistor; en Tjänster-posttyp driver tjänstearkiv, enskilda sidor och tjänstenavigering; Ninja Forms hanterar offertförfrågningar.",
        highlights: &[
            "Sage 10- och Acorn/Blade-tema med ACF Gutenberg-block och inställningssidor",
            "Anpassad Tjänster-posttyp med tjänstearkiv, enskilda sidor och tjänstenavigering",
            "Redaktörsstyrd hero-bild eller video, parallax, galleri, länkar, formulär och kontaktblock",
            "Offertförfrågningar via Ninja Forms och Yoast-brödsmulor",
        ],
        links: &[
            Link {
                label: "fagelskyddsgruppen.se",
                href: "https://fagelskyddsgruppen.se",
            },
            Link {
                label: "Tjänster",
                href: "https://fagelskyddsgruppen.se/tjanster/",
            },
        ],
    },
    Project {
        slug: "sveriges-tamfagelforening",
        title: "Sveriges Tamfågelförening",
        subtitle: "En medlemssajt för en svensk tamfågelförening",
        status: "Kund",
        categories: &[ProjectCategory::ClientWork, ProjectCategory::WebTooling],
        summary: "En långlivad föreningssajt med nyheter, artiklar, fågelträffar, artsidor, en styrelsekatalog och ett medlemsflöde med Swish.",
        tags: &["WordPress", "Underscores", "ACF", "Sass", "Contact Form 7"],
        problem: "En ideell förening behöver kunna publicera nyheter, evenemang, artiklar och styrelsekontakter utan en utvecklare, och medlemsregistreringen måste fungera för personer som betalar med Swish.",
        solution: "Ett anpassat Underscores-tema använder fasta sidmallar och ACF-fältgrupper för startsidan, föreningssidorna, styrelsen, förmånerna, sidhuvudet och sidfoten. Anpassade posttyper täcker artiklar, fågelträffar och arter; en onboarding-slider i tre steg samlar medlemsuppgifter och visar Swish-QR-koden.",
        highlights: &[
            "Anpassat Underscores-tema med Gulp/Sass-build och Fontello-ikonset",
            "Posttyper för artiklar, fågelträffar och arter, med ACF-fält för datum, platser och metadata",
            "Medlemsflöde i tre steg med Contact Form 7 och ett Swish-QR-betalsteg",
            "Styrelsekatalog plus fasta mallar för föreningen, förmåner, regler och länkar",
        ],
        links: &[
            Link {
                label: "sverigestamfagel.se",
                href: "https://sverigestamfagel.se",
            },
            Link {
                label: "Bli medlem",
                href: "https://sverigestamfagel.se/bli-medlem/",
            },
        ],
    },
    Project {
        slug: "ninjatay",
        title: "Ninjatay",
        subtitle: "En tvåspråkig sajt för repaccess, riggning och höghöjdsräddning",
        status: "Kund",
        categories: &[ProjectCategory::ClientWork, ProjectCategory::WebTooling],
        summary: "En svensk och engelsk företagssajt för en specialist på repaccess, byggd som ett WordPress-barnterna för fullständig sajtredigering med WPML.",
        tags: &["WordPress", "Full Site Editing", "Ona", "WPML", "Yoast"],
        problem: "En specialist som arbetar på höjd behöver en kompakt sajt som förklarar tekniska tjänster, bygger förtroende och fungerar på både svenska och engelska utan en tung byggkedja.",
        solution: "Ett blockbaserat Ona-barnterna håller layouten i redaktörsstyrda mallar och globala stilar, med ett litet anpassat stiltlager. WPML hanterar de svenska och engelska sidorna, Yoast täcker flerspråkig SEO, och WebP-konvertering, sidcache, SMTP-mejl och begränsning av inloggningsförsök täcker driftssidan.",
        highlights: &[
            "Ona-barnterna för fullständig sajtredigering med ett anpassat stiltlager",
            "Svenska och engelska sidor hanterade via WPML, med flerspråkig SEO",
            "Redaktörsstyrda hem-, om- och kontaktsidor byggda av blockmallar",
            "WebP-konvertering, sidcache, SMTP-mejl och begränsning av inloggningsförsök",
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
        subtitle: "Bidrag till rust-lang/rust-analyzer",
        status: "Uppströms",
        categories: &[ProjectCategory::RustSystems, ProjectCategory::OpenSource],
        summary: "Fokuserade fixar i Rust-språkservern. Jag använder rust-analyzer varje dag, så jag lagar delarna som är i vägen.",
        tags: &["Rust", "rust-analyzer", "Developer tooling"],
        problem: "rust-analyzer ligger bakom nästan varje Rust-redigerare. Små luckor i analysen eller redigerarbeteendet fortplantar sig genom hela Rust-verktygskedjan.",
        solution: "Jag skickar fokuserade fixar uppströms i stället för att underhålla en privat fork. Arbetet riktar sig mot beteenden som redigerare är beroende av varje dag.",
        highlights: &[
            "Sammanslagna ändringar i det officiella rust-analyzer-repot",
            "Fixar riktade mot vardagligt redigerar- och verktygsbeteende",
            "Uppströmsbidrag, inte en avvikande fork",
        ],
        links: &[Link {
            label: "rust-lang/rust-analyzer",
            href: "https://github.com/rust-lang/rust-analyzer",
        }],
    },
    Project {
        slug: "embedded-rust",
        title: "Inbäddad Rust & hårdvarusystem",
        subtitle: "Bare-metal-firmware för nordisk kisel",
        status: "FoU",
        categories: &[ProjectCategory::RustSystems],
        summary: "Bare-metal-experiment på nordiska mikrokontroller, byggda med async Rust.",
        tags: &["Embassy", "Ariel OS", "nRF54L15", "nRF52840"],
        problem: "Inbäddat arbete betyder oftast en C-verktygskedja, en åldrande HAL och en lång väg från prototyp till tillförlitlig firmware. Hårdvarubegränsningar avslöjar varje genväg.",
        solution: "Jag använder async Rust på Embassy och Ariel OS för att rikta mig direkt mot nordisk kisel. Periferi, timing och strömbeteende förblir explicit.",
        highlights: &[
            "Async bare-metal-firmware med Embassy",
            "Riktar sig mot mikrokontrollerna nRF54L15 och nRF52840",
            "Strukturerat kring Ariel OS för hårdvaruarbete på låg nivå",
        ],
        links: &[Link {
            label: "GitHub-profil",
            href: "https://github.com/SpiZeak",
        }],
    },
    Project {
        slug: "enterprise-wordpress",
        title: "Enterprise-WordPress & multisite-verktyg",
        subtitle: "Bedrock, Sage och ett nätverk med 600+ sajter",
        status: "Produktion",
        categories: &[
            ProjectCategory::ClientWork,
            ProjectCategory::WebTooling,
            ProjectCategory::OpenSource,
        ],
        summary: "Bedrock- och Sage-plattformar, inklusive ett multisite-nätverk med 600+ sajter, plus små verktyg för återkommande problem.",
        tags: &["Bedrock", "Sage", "Multisite", "WooCommerce"],
        problem: "Enterprise-WordPress-plattformar samlar på sig sajter, plugins och driftsättningsrutiner tills underhåll dominerar feature-arbetet. Multisite-nätverk multiplicerar varje strukturellt misstag över hundratals installationer.",
        solution: "Jag arkitekterar med Roots Bedrock och Sage så att konfiguration, beroenden och teman förblir versionshanterade och driftsättningsbara. Delade verktyg fångar upp återkommande problem i stället för att fixar dupliceras på enskilda sajter.",
        highlights: &[
            "Multisite-nätverk med 600+ sajter under en gemensam driftsmodell",
            "Bedrock- och Sage-arkitekturer med versionshanterad konfiguration",
            "Verktyg med öppen källkod för återkommande plattformsproblem",
        ],
        links: &[Link {
            label: "GitHub-profil",
            href: "https://github.com/SpiZeak",
        }],
    },
];
