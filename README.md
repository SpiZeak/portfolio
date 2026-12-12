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
```

## Docker

```bash
docker compose up --build
```

Runs the release web build behind Caddy at <http://localhost:7880>. Caddy
serves the SPA fallback so deep links such as `/work/devwp` and
`/notes/devwp-migration` resolve without a separate redirect host.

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
- `assets/images/` - real DevWP screenshots and profile avatar.
- `assets/images/work/{slug}/` - responsive screenshots for each live site.
- `public/fonts/` - self-hosted Instrument Serif and Inter subsets.
- `assets/styling/main.css` - global document defaults.
- `tailwind.css` - Tailwind v4 input and theme tokens.

The web build is a client-rendered SPA. `public/_redirects` maps deep links
such as `/work/spira-botanik` back to `index.html` on hosts that support
Netlify-style redirects, including Cloudflare Pages.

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
