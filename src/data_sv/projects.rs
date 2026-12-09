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
        subtitle: "Ett svenskt växtbibliotek med en engelsk upplaga",
        status: "Live",
        categories: &[ProjectCategory::Sites, ProjectCategory::WebTooling],
        summary: "Ett svenskt växtbibliotek med en engelsk upplaga: 131 artprofiler, skötselguider, en växtväljare med fyra frågor och en jämförelselåda, allt som en statisk Zola-sajt.",
        tags: &["Zola", "Tailwind CSS", "Tera", "PWA", "AVIF"],
        problem: "Ett växtbibliotek lever eller dör på bläddringshastighet och förtroende. Varje art behöver konsekvent skötseldata, de svenska och engelska versionerna måste hållas i takt, och sajten ska dessutom vara värd för en separat Rust-app under /quiz utan att de två service worker-tjänsterna slåss om cachar.",
        solution: "Strukturerat Zola-innehåll driver typad frontmatter för ljus, vatten, luftfuktighet, svårighetsgrad, djursäkerhet och storlek. Tailwind och små vanilla-skript hanterar sökning, jämförelse och väljaren, medan en avgränsad service worker förladdar de publika sidorna och uttryckligen lämnar /quiz till sin egen app.",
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
        subtitle: "Quaestio, en quizapp i Rust på spirabotanik.se/quiz",
        status: "Live",
        categories: &[ProjectCategory::Sites, ProjectCategory::RustSystems],
        summary: "En träningsapp i Dioxus fullstack för latinska växtnamn: 120 arter, betygsatta prov, standortfrågor med flerval, minnesövningar, historik och statistik.",
        tags: &["Rust", "Dioxus", "Axum", "SQLite", "PWA"],
        problem: "Att lära sig växtnamn kräver mer än en kortlista: betygsatta prov, upprepad träning och ett register över svaga arter. Appen måste dessutom ligga under /quiz på en sajt som redan äger origin-roten och sin egen service worker.",
        solution: "En enda Dioxus 0.7 fullstack-binär renderar klienten och serverfunktionerna, med SQLite för konton, försök och aktiva prov. Argon2 hashar lösenord, provsvaren sparas automatiskt och appen levererar egen manifestfil, ikoner och service worker under /quiz.",
        highlights: &[
            "120 arter bland perenner, träd, buskar och vintergröna växter, med ledtrådar och minnesregler",
            "Provbetyg S–F, standortfrågor med flerval, övning, minne, historik och statistik",
            "Argon2-auth, no-store-svar från SSR och en patch för base_path i dioxus-fullstack",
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
        subtitle: "Prisbevakning för fordonsgas och biogas i Sverige",
        status: "Live",
        categories: &[ProjectCategory::Sites, ProjectCategory::RustSystems],
        summary: "En prisbevakare för fordonsgas: en Cloudflare Worker skriven i Rust skrapar 15 leverantörssidor varje timme till D1, och ett Zola-gränssnitt jämför stationer, historik och trender.",
        tags: &["Rust", "Cloudflare Workers", "D1", "Zola", "Leaflet"],
        problem: "Priser för fordonsgas och biogas är utspridda på kommunala sidor och leverantörssidor utan gemensamt format. En användbar jämförelse kräver normaliserade priser, stationskoordinater, historik och ett sätt att upptäcka en dålig skrapning innan den når kartan.",
        solution: "En delad Rust-kärna håller leverantörsskraparna bakom en HttpClient-trait, så samma kod körs i en Cloudflare Worker och en fristående Axum-server. Workern skriver till D1 en gång i timmen; Pages Functions exponerar priser, trender, statistik och rapporter, och stationssidorna ritar historikdiagram i SVG.",
        highlights: &[
            "15 leverantörsskrapor, ett timschema och D1-migreringar som delas med en fristående Axum/SQLite-build",
            "Leaflet-karta med prissatta stationer och grå markörer för Energigas stationskatalog",
            "Verifiering av avvikelser, skrapningarnas status och besöksrapporter med honeypot och minnesbaserad begränsning",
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
        subtitle: "En portal för självbetjäning inom 3D-utskrift på maxadeprints.se",
        status: "Live",
        categories: &[ProjectCategory::Sites, ProjectCategory::RustSystems],
        summary: "En portal i Dioxus fullstack för en egen utskriftsfarm: ladda upp en STL eller 3MF, få en offert som tar hänsyn till slicern, följ kön i realtid och bläddra bland tidigare utskrifter.",
        tags: &["Rust", "Dioxus", "SQLite", "WebGL2", "Moonraker"],
        problem: "Att prissätta en utskrift för hand betyder att öppna en slicer, väga modellen och gissa kötiden. Kunderna måste sedan fråga efter status, och skrivarens verkliga tillstånd finns i Moonraker snarare än i butiken.",
        solution: "Offertmotorn uppskattar vikten från meshvolym och ytarea, läser exakta värden från 3MF-slicens metadata när sådana finns och prissätter material, kvalitet, infill, uppsättning och express. Dioxus-serverfunktioner och SQLite sparar ordrarna; en WebSocket skickar ändringar; Moonraker levererar status och köuppskattningar i realtid.",
        highlights: &[
            "Strukturmedveten STL/3MF-parsning, inklusive komponenter och byggtransformer, med en kalibrerad vikt- och tidsmodell",
            "Egen WebGL2-förhandsvisning av STL utan three.js, plus ett publikt bibliotek med tidigare utskrifter",
            "Adminkö med cookie-baserad inloggning, redigerbara avgifter, ordermejl via Mailgun och status från Moonraker i realtid",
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
        summary: "En kompakt kaffereferens: espressodrycker, pour over och brygguider, alla med malningsgrad, temperatur, bryggratio och utrustning i ett enhetligt receptformat.",
        tags: &["Zola", "Tailwind CSS", "Tera", "SEO"],
        problem: "Kafferecept ligger oftast begravda i långa artiklar, och siffrorna som spelar roll (dos, malningsgrad, temperatur, tid) formateras olika på varje sajt. En hembryggare behöver kunna jämföra metoder snabbt.",
        solution: "Zola-sektioner och typad frontmatter ger varje dryck och guide samma fält. Tera-partials bygger receptkorten och guidelänkarna, Tailwind hanterar den varma ljusa och mörka designen, och ett skript som körs före första renderingen applicerar det sparade temat utan att sidan blinkar.",
        highlights: &[
            "Tio drycker inom espresso, pour over och bryggkaffe",
            "Tre steg-för-steg-guider med utrustningslistor och ett enhetligt receptkort",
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
        subtitle: "En sajt för fågelskyddstjänster riktad till fastighetsägare",
        status: "Kunduppdrag",
        categories: &[ProjectCategory::ClientWork, ProjectCategory::WebTooling],
        summary: "En svensk sajt för fågelskydd och förebyggande arbete: ett Sage 10-tema, strukturerade tjänstesidor, ACF-sidblock och formulär för offertförfrågningar.",
        tags: &["WordPress", "Roots Sage", "ACF", "Blade", "Bootstrap"],
        problem: "Ett tjänsteföretag behöver kunna publicera nya tjänster, gallerier och kontaktpersoner utan att layouten går sönder. Varje tjänstesida måste också vara tillräckligt enhetlig för att kunna jämföras och offereras.",
        solution: "Sajten kör ett Roots Sage 10-tema med Acorn och Blade-vyer. ACF-block täcker hero, text, parallax, galleri, tjänster, länkar, formulär och kontaktlistor; en Tjänster-posttyp driver tjänstearkiv, enskilda sidor och tjänstenavigering; Ninja Forms hanterar offertförfrågningarna.",
        highlights: &[
            "Sage 10- och Acorn/Blade-tema med ACF-block för Gutenberg och inställningssidor",
            "Anpassad Tjänster-posttyp med tjänstearkiv, enskilda sidor och tjänstenavigering",
            "Stor bild eller video, parallax, galleri, länkar, formulär och kontaktblock som redaktören hanterar",
            "Offertförfrågningar via Ninja Forms och brödsmulor från Yoast",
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
        status: "Kunduppdrag",
        categories: &[ProjectCategory::ClientWork, ProjectCategory::WebTooling],
        summary: "En långvarig föreningssajt med nyheter, artiklar, fågelträffar, artsidor, styrelsekatalog och ett medlemsflöde med Swish.",
        tags: &["WordPress", "Underscores", "ACF", "Sass", "Contact Form 7"],
        problem: "En ideell förening behöver kunna publicera nyheter, evenemang, artiklar och styrelsekontakter utan en utvecklare, och medlemsregistreringen måste fungera för personer som betalar med Swish.",
        solution: "Ett anpassat Underscores-tema använder fasta sidmallar och ACF-fältgrupper för startsidan, föreningssidorna, styrelsen, förmånerna, sidhuvudet och sidfoten. Anpassade posttyper täcker artiklar, fågelträffar och arter; en introduktionsguide i tre steg samlar medlemsuppgifterna och visar Swish-QR-koden.",
        highlights: &[
            "Anpassat Underscores-tema med Gulp/Sass-build och ikoner från Fontello",
            "Posttyper för artiklar, fågelträffar och arter, med ACF-fält för datum, platser och metadata",
            "Medlemsflöde i tre steg med Contact Form 7 och ett betalsteg med Swish-QR",
            "Styrelsekatalog plus fasta mallar för föreningen, förmånerna, reglerna och länkarna",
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
        status: "Kunduppdrag",
        categories: &[ProjectCategory::ClientWork, ProjectCategory::WebTooling],
        summary: "En svensk och engelsk företagssajt för en specialist på repaccess, byggd som ett barnterna till WordPress med fullständig sajtredigering och WPML.",
        tags: &["WordPress", "Full Site Editing", "Ona", "WPML", "Yoast"],
        problem: "En specialist som arbetar på höjd behöver en kompakt sajt som förklarar tekniska tjänster, bygger förtroende och fungerar på både svenska och engelska utan en tung byggprocess.",
        solution: "Ett blockbaserat Ona-barnterna håller layouten i redaktörsstyrda mallar och globala stilar, med ett litet eget CSS-lager. WPML hanterar de svenska och engelska sidorna, Yoast täcker flerspråkig SEO, och WebP-konvertering, sidcache, SMTP-mejl och begränsning av inloggningsförsök hanterar driftdelen.",
        highlights: &[
            "Ona-barnterna för fullständig sajtredigering med ett eget CSS-lager",
            "Svenska och engelska sidor via WPML, med flerspråkig SEO",
            "Hem-, om- och kontaktsidor som redaktören bygger med blockmallar",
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
        solution: "Jag skickar fokuserade fixar uppströms i stället för att underhålla en egen fork. Arbetet riktar sig mot beteenden som redigerare är beroende av varje dag.",
        highlights: &[
            "Ändringar som har mergats i det officiella rust-analyzer-repot",
            "Fixar för vardagligt beteende i redigerare och verktyg",
            "Bidrag uppströms i stället för en egen fork",
        ],
        links: &[Link {
            label: "rust-lang/rust-analyzer",
            href: "https://github.com/rust-lang/rust-analyzer",
        }],
    },
    Project {
        slug: "embedded-rust",
        title: "Inbäddad Rust & hårdvarusystem",
        subtitle: "Bare-metal-firmware för nordiska mikrokontroller",
        status: "FoU",
        categories: &[ProjectCategory::RustSystems],
        summary: "Bare-metal-experiment på nordiska mikrokontroller, byggda med async Rust.",
        tags: &["Embassy", "Ariel OS", "nRF54L15", "nRF52840"],
        problem: "Inbäddat arbete betyder oftast en C-verktygskedja, en åldrande HAL och en lång väg från prototyp till tillförlitlig firmware. Hårdvarubegränsningar avslöjar varje genväg.",
        solution: "Jag använder async Rust på Embassy och Ariel OS för att rikta mig direkt mot nordisk hårdvara. Periferi, timing och strömförbrukning hålls explicit.",
        highlights: &[
            "Async bare-metal-firmware med Embassy",
            "Riktar sig mot mikrokontrollerna nRF54L15 och nRF52840",
            "Byggt kring Ariel OS för hårdvaruarbete på låg nivå",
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
        summary: "Bedrock- och Sage-plattformar, inklusive ett multisite-nätverk med 600+ sajter, plus små verktyg för problem som återkommer.",
        tags: &["Bedrock", "Sage", "Multisite", "WooCommerce"],
        problem: "Enterprise-WordPress-plattformar samlar på sig sajter, plugins och driftsättningsrutiner tills underhållet tar över vidareutvecklingen. Multisite-nätverk förstärker varje strukturellt misstag i hundratals installationer.",
        solution: "Jag bygger arkitekturen med Roots Bedrock och Sage så att konfiguration, beroenden och teman förblir versionshanterade och driftsättningsbara. Delade verktyg fångar upp återkommande problem i stället för att samma fix dupliceras på varje sajt.",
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
