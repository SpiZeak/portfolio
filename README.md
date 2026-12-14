# Max Trewhitt

A portfolio for Max Trewhitt (SpiZeak). The home page is a hub that links into
the deeper pages. Selected work lives at `/work`, including DevWP at
`/work/devwp`, ventures at `/ventures`, the toolbox at `/notes`, the biography
at `/about`, and contact details at `/contact`. There are no section anchors in
the navigation.
Every standalone page starts with a breadcrumb trail instead of a back link.

Work has one detail page per project at `/work/{slug}`. Each case study
includes role, period, team, outcome, related notes, and desktop, tablet, and
mobile screenshots for the live sites. The Elezta case study covers the SaaS
platform, admin panel, and marketing site, with an architecture diagram and a
note on the shared backend. Client builds include Fågelskyddsgruppen, Sveriges
Tamfågelförening, and Ninjatay.

The toolbox at `/notes` collects the tools and languages, the Rust and
WordPress deep dives, and the notes. Technology pages live at
`/stack/{slug}`. Notes are individual pages at `/notes/{id}`; project pages
link to the relevant notes, and the note page links back to the projects that
reference it.

The Trewhitt site is served in English at `trewhitt.au` and
`max.trewhitt.au`, and in Swedish at `trewhitt.se` and `max.trewhitt.se`.
`https://trewhitt.au` is the canonical URL for this build.

## Run

```bash
dx serve
```

The canonical and hreflang URLs follow the request host. On the default port
the same dev server serves both languages through a query parameter:

- `http://localhost:8080/?lang=en` for English
- `http://localhost:8080/?lang=se` for Swedish

Production keeps `https://trewhitt.au` and `https://trewhitt.se`.

## Build

```bash
dx build --web --release
python3 scripts/prerender.py \
    --root target/dx/portfolio/release/web/public \
    --out /tmp/portfolio-public \
    --chrome google-chrome-stable
```

The second step loads every route from both sitemaps in headless Chrome and
writes `/tmp/portfolio-public/en` and `/tmp/portfolio-public/sv`. Each tree has
per-page titles, descriptions, canonicals, hreflang, Open Graph, Twitter, and
JSON-LD in the raw HTML, plus a real `404.html`.

## Docker

```bash
docker compose up --build
```

The build stage installs Chromium, runs the prerender, and writes both locale
trees. Caddy maps `trewhitt.au` to `/srv/en` and `trewhitt.se` to `/srv/sv`,
serves the prerendered files directly, and keeps a real 404 for unknown paths.
The final image stays Caddy-only. The build takes longer because Chromium is
installed and every route is rendered once.

## Structure

- `src/data.rs` - typed content contract, English copy, and the `Locale` type.
- `src/data_sv/` - Swedish copy for `trewhitt.se`; `content.rs` covers page
  chrome and sections, `projects.rs` covers selected work.
- `src/routes.rs` - client-side routes and the shared page shell.
- `src/components/` - page sections, the device gallery, shared primitives,
  and inline SVG icons.
- `src/views/` - the home hub, work index, project detail, DevWP, ventures,
  toolbox, technology detail, note detail, about, contact, and not found views.
- `src/screenshots.rs` - per-project desktop, tablet, and mobile assets.
- `src/seo.rs` - description truncation and JSON-LD builders.
- `src/components/seo_head.rs` - managed per-page head writer.
- `scripts/prerender.py` - headless Chrome prerender for both locales.
- `assets/images/` - real DevWP screenshots and profile avatar.
- `assets/images/work/{slug}/` - responsive screenshots for each live site.
- `public/fonts/` - self-hosted Instrument Serif and Inter subsets.
- `public/robots-en.txt` and `public/robots-sv.txt` - host-specific robots files.
- `public/sitemap-en.xml` and `public/sitemap-sv.xml` - 28 URLs per locale with
  hreflang alternates and `x-default`.
- `public/og-default.png` - 1200x630 social card for pages without a screenshot.
- `public/avatar-640.avif` - stable portrait used by Person JSON-LD.
- `assets/styling/main.css` - global document defaults.
- `tailwind.css` - Tailwind v4 input and theme tokens.

The app is still a client-rendered SPA. The prerender step exists so crawlers
and social scrapers get real HTML before the wasm bundle runs. Client-side
navigation still reloads the document until internal anchors move to Dioxus
`Link` components.

## Assets

- `assets/images/devwp-sites.webp` - DevWP sites list screenshot.
- `assets/images/devwp-site-detail.webp` - DevWP site detail screenshot.
- `assets/images/work/{slug}/desktop.webp`, `tablet.webp`, and `mobile.webp` -
  responsive screenshots for each live site.
- `assets/images/logos/{slug}.svg`, `.png`, `.webp`, and `.jpg` - brand marks
  for projects and ventures that have an owned logo.
- `assets/images/work/elezta/` - the Elezta marketing site at desktop, tablet,
  and mobile widths.
- `assets/images/spizeak-avatar.avif` - high-resolution portrait avatar.
- `public/fonts/` - Instrument Serif and Inter, served locally to avoid third-party font requests.
