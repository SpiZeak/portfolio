# Max Trewhitt

A single-page portfolio for Max Trewhitt (SpiZeak). It covers DevWP, Elezta,
Trewhitt, Osolo, live sites such as Spira Botanik, Växtquizet, Gasjakten,
Gyllene Koppen, and Maxade Prints, client builds for Fågelskyddsgruppen and
Sveriges Tamfågelförening, and Ninjatay, selected engineering work, short
technical notes, and contact links.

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

## Structure

- `src/data.rs` - typed content contract, English copy, and the `Locale` type.
- `src/data_sv/` - Swedish copy for `trewhitt.se`; `content.rs` covers page
  chrome and sections, `projects.rs` covers selected work.
- `src/components/` - page sections, shared primitives, and inline SVG icons.
- `src/views/` - the single home view.
- `assets/images/` - real DevWP screenshots and profile avatar.
- `public/fonts/` - self-hosted Instrument Serif and Inter subsets.
- `assets/styling/main.css` - global document defaults and the project dialog.
- `tailwind.css` - Tailwind v4 input and theme tokens.

## Assets

- `assets/images/devwp-sites.webp` - DevWP sites list screenshot.
- `assets/images/devwp-site-detail.webp` - DevWP site detail screenshot.
- `assets/images/spizeak-avatar.avif` - high-resolution portrait avatar.
- `public/fonts/` - Instrument Serif and Inter, served locally to avoid third-party font requests.
