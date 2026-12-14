# SEO audit: Max Trewhitt portfolio

> Status: most P0 and P1 items are now implemented. See `SEO-FIXES.md` for the
> applied changes, verification evidence, and the remaining `Link` migration.

Date: 2026-12-14
Scope: Rust/Dioxus source, release build, rendered pages, deployment config
Result: **Lighthouse mobile SEO 92, accessibility 100, best practices 100**

The score is misleading. Lighthouse renders JavaScript, so it sees the post-hydration page. Raw HTML for every route is a blank shell. Social crawlers, AI crawlers, and any non-JS client see no content and no per-page metadata.

## What was checked

- Read all 6,018 lines of Rust plus `index.html`, `Caddyfile`, `Dockerfile`, `Dioxus.toml`, `Cargo.toml`.
- Built `dx build --web --release` and served it with history fallback.
- Crawled 27 routes in headless Chrome and extracted title, description, canonical, hreflang, headings, images, JSON-LD, word count.
- Tested raw HTML with `curl` for `/`, `/work`, `/about`, `/notes/devwp-migration`, `/missing-page`.
- Tested client-side router navigation with `pushState` + `popstate`.
- Ran Lighthouse mobile and two performance traces (desktop and Slow 4G / 4x CPU).
- Checked all outbound links.

## Priority summary

| Priority | Issue | Impact |
|---|---|---|
| P0 | Every URL returns the same blank HTML shell | Non-JS crawlers and social scrapers see nothing. Googlebot must render 939 KB of wasm to see content |
| P0 | No `robots.txt` or `sitemap.xml` | Lighthouse's only SEO failure. SPA fallback returns HTML 200 for both paths |
| P0 | Unknown routes return HTTP 200 | Soft 404s, crawl waste, `noindex` only appears after JS |
| P0 | Internal links are full page reloads, but SPA navigation leaks head tags | Every click re-parses 939 KB wasm. Real router navigation accumulates 2, 3, 4, 5 canonicals |
| P0 | 17 of 26 indexable pages have no `og:image`, no Twitter tags | Broken or plain link previews on every share |
| P1 | Meta descriptions up to 809 characters | Google truncates at about 155. Notes lose their useful summary |
| P1 | No structured data | No Person, WebSite, BreadcrumbList, BlogPosting signals |
| P1 | Image bytes inflated 4x to 6x by the asset pipeline | Source 56 KB image ships at 349 KB. No `srcset` |
| P1 | Thin pages | Ventures 51 words, Notes index 51, Contact 71, notes 90 to 165 |
| P2 | Missing `x-default`, weak titles, dead `_redirects`, no dates/feed | Lower relevance and freshness signals |

## P0: every URL serves the same blank shell

Evidence:

```text
GET http://127.0.0.1:7999/work
<title>Max Trewhitt | Co-Founder & CTO</title>
<body><div id="main"></div><script type="module" async ...></script></body>
```

Raw body word count:

| Route | Raw body words |
|---|---|
| `/` | 0 |
| `/work` | 0 |
| `/about` | 0 |
| `/notes/devwp-migration` | 0 |

Every deep route returns the home title, no description, no canonical, no hreflang, no OG tags, and no content. The Swedish domain is served by the same bundle, so raw HTML on `trewhitt.se` also says `<html lang="en-AU">` until JavaScript runs.

Why it matters:

- Googlebot can render JavaScript, but indexing is slower and less reliable for a 939 KB wasm app.
- Bing, social scrapers (LinkedIn, Slack, Facebook, X), and AI crawlers (GPTBot, ClaudeBot, PerplexityBot) generally do not execute the bundle. They see a blank page.
- `og:title`, `og:description`, `og:image`, canonical, and hreflang are all invisible to them.

Fix:

Prerender every route to static HTML at build time. Two viable paths:

1. **Prerender with the current app.** Run a headless browser against a local server for each route and locale, then write `dist/en/<path>/index.html` and `dist/sv/<path>/index.html`. Serve the English tree on `trewhitt.au` and the Swedish tree on `trewhitt.se`. Use Chromium host resolver rules (`MAP trewhitt.au 127.0.0.1`, `MAP trewhitt.se 127.0.0.1`) so `site_urls::resolve()` emits production canonicals and hreflang. This works with the current host-based locale logic and needs no Rust changes.
2. **Dioxus SSG.** `dx build --web --ssg` exists in 0.8.0-alpha.4, but it requires fullstack and the derive's `Route::static_routes()` excludes `/:slug` and `/:id`. You must supply the 12 project and 7 note routes explicitly, and build twice, once per locale, because the app selects language from the hostname.

Do not rely on client-side rendering alone. It is the root cause of the missing metadata, the Swedish `lang` bug, and the LCP render delay.

Interim option: an edge worker (Cloudflare HTMLRewriter, for example) can inject per-path title, description, canonical, OG, and hreflang into the shell before it reaches the client. This fixes social previews without changing the Rust app, but you must keep the route map in sync with `data.rs`.

## P0: internal navigation is a full reload, and SPA mode leaks head tags

`index.html` is a blank shell. Every internal link is a plain `<a href>` (`src/components/navbar.rs:47`, `src/components/footer.rs:19`, `src/components/primitives.rs:103`, `src/components/projects.rs:171`, `src/components/notes.rs:28`, `src/components/breadcrumbs.rs:47`). Dioxus 0.8 only intercepts clicks through its `Link` component. Clicking Work triggers a new document request, a new JS request, and a new wasm request:

```text
GET /work
GET /assets/portfolio-dxhd385ea5d344a6476.js
GET /assets/portfolio_bg-dxh318f8a90beb242a4.wasm
```

The "SPA keeps the previous scroll position" effect in `src/routes.rs:57` never runs because the document is replaced.

The trap: switching to `Link` without fixing head management makes SEO worse. Simulated router navigation (`pushState` + `popstate`, the same path Dioxus uses) shows `document::Meta` and `document::Link` are append-only in 0.8.0-alpha.4:

| Navigation | Canonicals in `<head>` | Descriptions | `og:url` tags | Hreflang links |
|---|---|---|---|---|
| `/work` | 1 | 1 | 1 | 2 |
| then `/notes` | 2 | 2 | 2 | 4 |
| then `/notes/devwp-migration` | 3 | 3 | 3 | 6 |
| then `/about` | 4 | 4 | 4 | 8 |
| then `/` | 5 | 5 | 5 | 10 |

The first canonical wins. After one SPA navigation, the current page can canonicalize to the previous page. `document::Title` updates correctly, but `Meta` and `Link` do not remove themselves.

Fix both together:

- Replace internal anchors with `Link { to: Route::... }`. `Link` renders a normal `<a href>`, so crawlers still see links.
- Replace the append-only head writes with one managed head update. On each `PageMeta` mount, remove all `[data-seo]` tags, then insert the new set. Alternatively, wrap each head tag in a component with `use_drop` that removes it by id.

Example head manager:

```rust
#[component]
pub fn SeoHead(tags: Vec<SeoTag>) -> Element {
    let json = serde_json::to_string(&tags).unwrap_or_default();
    use_effect(move || {
        let _ = document::eval(&format!(r#"
            (() => {{
                document.querySelectorAll('[data-seo]').forEach(e => e.remove());
                for (const t of {json}) {{
                    const el = document.createElement(t.tag);
                    for (const [k, v] of Object.entries(t.attrs)) el.setAttribute(k, v);
                    el.setAttribute('data-seo', '');
                    document.head.appendChild(el);
                }}
            }})();
        "#));
    });
    VNode::empty()
}
```

Example internal link:

```rust
Link {
    to: Route::WorkIndex {},
    class: "nav-link text-sm text-muted hover:text-ink",
    "Work"
}
```

If you keep the current full-reload behavior, metadata stays correct because every page is a fresh document. But every click pays the wasm cost. That is a poor trade for a site that already has a router.

## P0: no robots.txt or sitemap.xml

Evidence:

```text
GET /robots.txt   -> 200 text/html  (the app shell)
GET /sitemap.xml  -> 200 text/html  (the app shell)
```

Lighthouse mobile SEO failed exactly one audit: `robots-txt` ("robots.txt is not valid", 101 errors). Everything else passed.

The repo contains `public/_redirects` (Netlify syntax: `/devwp /work/devwp 301` and `/* /index.html 200`), but deployment is Caddy. Caddy ignores that file and serves it as a public asset. The `/devwp` redirect only happens through inline JavaScript in `index.html:40`, so a crawler that does not execute JS sees a 200 page with no redirect.

Fix:

- Add host-specific `robots.txt` with a `Sitemap:` line.
- Generate a sitemap from `PROJECTS`, `DEVWP_PROJECT`, and `NOTES` so it cannot drift. Include `xhtml:link` hreflang alternates and `x-default`.
- Add a test that asserts the sitemap URL count and the presence of every project slug and note id.
- Add `redir /devwp /work/devwp 301` in Caddy.
- Remove `public/_redirects` unless a Netlify deploy still needs it.

There are 26 indexable URLs per language: 7 static routes, 12 project pages, 7 notes. That is 52 URLs across both domains.

## P0: soft 404s

Evidence:

```text
GET /no-such-page  -> 200
```

After JavaScript, the page has `<meta name="robots" content="noindex">` (`src/views/not_found.rs:25`), but the HTTP status is 200 and the raw HTML has no `noindex`. Non-JS crawlers can index an unlimited number of soft 404 URLs. The 404 page also emits a canonical and hreflang alternates to the invalid path.

Fix:

- Serve a real `404.html` with status 404 from Caddy.
- Add `<meta name="robots" content="noindex">` to that static file.
- Add `X-Robots-Tag: noindex` to 404 responses.
- Suppress canonical and hreflang on the `NotFound` view. A 404 should not declare a canonical.

Caddy sketch:

```caddyfile
handle {
    try_files {path} {path}/index.html
    file_server
}

handle_errors {
    @404 expression {http.error.status_code} == 404
    rewrite @404 /404.html
    header X-Robots-Tag "noindex"
    file_server
}
```

This only works after prerendering. With a global SPA fallback, Caddy cannot distinguish `/work/elezta` from `/work/nope`.

## P0: social previews and descriptions

Rendered crawl (27 routes):

- `og:image` present on 9 of 26 indexable pages (the project pages with screenshots).
- Missing on home, work, DevWP, ventures, notes index, about, contact, the three non-screenshot projects, and all 7 notes.
- No `twitter:card`, `twitter:title`, `twitter:description`, or `twitter:image` anywhere.
- `og:type` is `website` on every page, including notes. It should be `article` for notes.
- No `og:image:width`, `og:image:height`, `og:image:type`, or `og:image:alt`.
- Project OG images are 1440x900. The common social card is 1.91:1 (1200x630), so they get cropped.

Meta description lengths:

| Page type | Range | Recommendation |
|---|---|---|
| Home | 143 | Good |
| Work | 128 | Good |
| About | 138 | Good |
| Contact | 110 | Expand slightly |
| DevWP | 113 | Expand slightly |
| Ventures | 51 | Expand to 140-155 |
| Notes index | 64 | Expand to 140-155 |
| Projects | 127-279 | Trim to 155 |
| Notes | 435-809 | Add a dedicated 150-character summary |

`src/views/note.rs:27` uses the entire note body as the description. That is why note descriptions are 435 to 809 characters.

Fix:

- Add a `summary` field to `Note` and use it for the meta description. Do not truncate prose in the view.
- Truncate project summaries at a word boundary to 155 characters.
- Add a default 1200x630 OG image for pages without a screenshot.
- Add Twitter card tags.
- Add `og:type = article` for notes, plus `article:published_time` and `article:modified_time`.
- Add `og:image:alt`.

## P1: structured data

No page has JSON-LD (`script[type="application/ld+json"]` count is 0 on all 27 routes).

Add:

- `Person` site-wide, with `@id`, name, alternateName, jobTitle, description, url, image, sameAs (GitHub, Ko-fi), worksFor Elezta, memberOf or worksFor Osolo, knowsAbout, knowsLanguage, and a city-level location (Stockholm or Örebro, Sweden). Do not publish a street address.
- `WebSite` with `@id`, url, name, inLanguage, publisher pointing to the Person.
- `BreadcrumbList` on every page that shows breadcrumbs. The `Crumb` data already exists in `src/components/breadcrumbs.rs`.
- `BlogPosting` on notes, with headline, description, dates, author, mainEntityOfPage, image, inLanguage.
- `CreativeWork` or `SoftwareApplication` on project pages. DevWP is a good `SoftwareApplication` with `codeRepository`, `applicationCategory`, `operatingSystem`, and a free offer.

Example Person block:

```json
{
  "@context": "https://schema.org",
  "@type": "Person",
  "@id": "https://trewhitt.au/#person",
  "name": "Max Trewhitt",
  "alternateName": "@SpiZeak",
  "jobTitle": "Co-Founder & CTO",
  "description": "I build native tools and web platforms, mostly in Rust and TypeScript.",
  "url": "https://trewhitt.au",
  "image": "https://trewhitt.au/assets/spizeak-avatar.avif",
  "sameAs": [
    "https://github.com/SpiZeak",
    "https://ko-fi.com/spizeak"
  ],
  "worksFor": {
    "@type": "Organization",
    "name": "Elezta",
    "url": "https://elezta.se"
  },
  "knowsAbout": ["Rust", "Dioxus", "WordPress", "WooCommerce", "Docker", "TypeScript", "SQLite", "Linux"],
  "knowsLanguage": ["en", "sv"],
  "homeLocation": {
    "@type": "Place",
    "address": { "@type": "PostalAddress", "addressLocality": "Stockholm", "addressCountry": "SE" }
  }
}
```

Implementation note: render JSON-LD in the body or manage it with the same `[data-seo]` replacement as the other head tags. `document::Script` is also append-only in alpha.4, so repeated SPA navigation would leave stale JSON-LD.

## P1: image weight and responsive images

The asset pipeline is inflating screenshots. Source files are already optimized, but the bundled WebP is re-encoded at quality 100:

| Image | Source | Bundled | Ratio |
|---|---|---|---|
| Elezta desktop | 56 KB (1440x900) | 349 KB | 6.2x |
| Elezta tablet | 41 KB (834x1112) | 254 KB | 6.1x |
| Elezta mobile | 25 KB (390x844) | 99 KB | 4.0x |

`identify -verbose` on the bundled file reports `Quality: 100`. Source files are lossy WebP. Dioxus/manganis re-encodes them through the image crate, which writes WebP at very high quality. The Docker build does `rm -rf target/dx` first, so this is not stale output. It is the current pipeline.

Other image issues:

- The hero avatar is 1280x1280 at 250 KB but displayed at 320x320 (`src/components/hero.rs:61`). It has no `srcset`, no `fetchpriority`, and no `decoding` attribute.
- Project thumbnails ship 1440x900 images on mobile (`src/components/projects.rs:175`). The tablet and mobile variants already exist in `screenshots.rs` but are only used on project detail galleries.
- All images have alt text and width/height, which is good.
- Alt text is generic ("Screenshot: Elezta", "Screenshot: Elezta · Desktop (1440 × 900)"). It describes the device, not the UI.
- Source file names are generic (`desktop.webp`, `tablet.webp`, `mobile.webp`). Bundled names become `desktop-<hash>.webp`, losing project keywords.

Fix:

- Add `srcset`/`sizes` for the avatar (320, 640, 1280) and project thumbnails (390, 834, 1440).
- Add `fetchpriority="high"` and `decoding="async"` to the hero avatar if it is the LCP element.
- Write content-specific alt text, for example "Elezta work orders screen with status filters and invoice totals". Keep device and viewport in the visible caption.
- Rename source files to include the project and context, for example `elezta-work-orders-desktop.webp`.
- Either serve large screenshots from `public/` so they are copied byte-for-byte, or post-process the bundled assets, or verify whether a newer dx release fixes the re-encode. Add a CI check that fails when a bundled image is larger than its source.
- Generate 1200x630 social images for OG tags.

Measured home resources in the dev preview (uncompressed):

| Resource | Size |
|---|---|
| `portfolio_bg.wasm` | 939 KB |
| Elezta desktop screenshot | 349 KB |
| Avatar | 244 KB |
| Spira screenshot | 114 KB |
| Vaxtquizet screenshot | 100 KB |
| JS | 56 KB |
| Inter font | 48 KB |
| Tailwind CSS | 37 KB |
| Instrument Serif fonts | 43 KB |

Production Caddy compresses, but the wasm parse and compile cost remains.

Performance trace on Slow 4G with 4x CPU slowdown: LCP 1.6 s, with 750 ms of render delay. The LCP element is discovered only after hydration. Prerendering removes most of that delay. Lighthouse also reported CLS 0.423 in its agentic run, likely from inserting the entire app into an empty body. The trace showed CLS 0 on a clean run, so treat the Lighthouse number as a symptom of client-only rendering, not a stable metric.

## P1: thin content

Approximate word counts from `main`:

| Route | Words |
|---|---|
| `/ventures` | 51 |
| `/notes` | 51 |
| `/contact` | 71 |
| Notes pages | 90-165 |
| DevWP | 225 |
| Project pages | 208-376 |
| About | 374 |
| Home | 392 |
| Work index | 974 |

Ventures is a page of two links. Notes index is a list of titles. Notes pages are short. For a personal portfolio this is not fatal, but it limits ranking for anything beyond brand queries.

Fix:

- Expand Ventures to 200+ words: what Elezta does, what Osolo does, Max's role at each, the kind of work each takes on, and links to both.
- Add a 1-2 sentence summary and a date to each row on the Notes index.
- Either expand notes to 300-600 words with a code snippet, diagram, or result, or merge related notes into fewer, stronger articles.
- Add a consulting or services page targeting the commercial queries: "Rust developer Sweden", "Dioxus developer", "WordPress consultant Stockholm", "WooCommerce consultant Örebro". Link it to Osolo contact. This is the biggest commercial SEO gap.
- Add a visible author byline and date to notes for E-E-A-T.

## P1: international signals

The runtime implementation is good:

- Host-based language selection in `src/site_urls.rs`.
- Correct canonicals per domain.
- `hreflang="en-AU"` and `hreflang="sv-SE"` links.
- `og:locale` and `og:locale:alternate`.
- Mirrored content and tests.

Remaining issues:

- All hreflang and canonical tags are JavaScript-only. Non-JS crawlers never see them.
- No `x-default`. Add it, pointing to the English URL.
- Raw HTML on `trewhitt.se` says `lang="en-AU"` until the effect in `src/main.rs:52` runs.
- No `Content-Language` response header. Add `en-AU` for `.au` and `sv-SE` for `.se` in Caddy.
- Swedish URLs use English slugs (`/work`, `/notes`, `/work/elezta`). This works with hreflang, but Swedish slugs would improve relevance. It is optional and requires 301s.

## P2: polish items

- `index.html:2` hardcodes `lang="en-AU"`. Prerender should emit the correct `lang` per domain.
- `src/main.rs:64` adds a second `<meta charset>` on top of the static one. Keep one.
- `src/main.rs:72` uses `rel="alternate icon"`, which is not a valid icon relation. Use `rel="icon"` with `sizes`, plus `apple-touch-icon`.
- `theme-color` is only added after JavaScript. Add it to the static head.
- No `site.webmanifest` or `apple-touch-icon`. Add them if you want installable/PWA signals.
- Not a problem: all 27 routes have exactly one `h1`, no duplicate IDs, all images have alt and dimensions, and all outbound links return 200 except `ko-fi.com` which returns 403 to curl but works in a browser.
- The project filters in `src/components/projects.rs:60` are buttons, not links. Category-filtered views are not crawlable. If "Rust", "WordPress", or "client work" are target queries, create real category landing pages.
- `public/_redirects` is dead configuration under Caddy. Right now `/devwp` is a client-side redirect only.
- Caddy sets immutable caching for assets, which is good. It does not set `Cache-Control: no-cache` for `index.html`, `Content-Language`, security headers, or a 404 handler.
- Caddy listens on `:7880` with no TLS. If port 7880 is exposed directly, the site is HTTP-only while canonicals and OG URLs are HTTPS. Verify TLS termination and an HTTP-to-HTTPS redirect at the edge. Add HSTS if TLS is terminated here.
- The 404 page emits canonical and hreflang for the invalid path. Suppress both.
- The screenshot lightbox adds a second `h2` ("Responsive screenshots: Elezta") to every project page even when closed. It is harmless but clutters the heading outline. Use a non-heading element or render the dialog only when open.
- Titles are short but generic. Suggested improvements:
  - Work: `Work | Rust, Dioxus & WordPress projects | Max Trewhitt`
  - Ventures: `Ventures | Elezta & Osolo | Max Trewhitt`
  - Notes: `Engineering notes | Rust, Dioxus & WordPress | Max Trewhitt`
  - About: `About Max Trewhitt | Rust & WordPress engineer`
  - Contact: `Contact & consulting | Max Trewhitt`
- Add `rel="me"` to the GitHub and Ko-fi links for identity signals.
- Add an RSS or Atom feed for notes and a `<link rel="alternate" type="application/rss+xml">` in the head.
- Add an `llms.txt` file with an H1 and links to Work, About, Notes, and Contact. AI crawlers do not execute JavaScript, so this is a low-cost complement to prerendering.
- Consider `lastmod` in the sitemap and `dateModified` in JSON-LD. The data model currently has no dates.

## Strengths worth keeping

- Clean, descriptive route structure with lowercase hyphenated slugs.
- One `h1` per page, logical `h2` structure, breadcrumbs, skip link, and landmarks.
- Every image has `alt`, `width`, and `height`. Below-fold images use `loading="lazy"` and `decoding="async"`.
- Canonical, hreflang, OG title, OG description, and OG URL are correct once rendered.
- Host-aware language selection with tests. The Swedish content mirrors the English structure.
- Self-hosted fonts with preloads, small CSS, and immutable hashed assets.
- Lighthouse accessibility 100 and best practices 100.
- Outbound links are healthy.

## Recommended order of work

1. Add `robots.txt` and host-aware `sitemap.xml`. Add a test that keeps the sitemap in sync with `data.rs`.
2. Add Caddy `301` for `/devwp`, trailing slashes, and `www`/`max` hosts. Add a real 404 handler, `X-Robots-Tag`, `Content-Language`, and `Cache-Control` for HTML.
3. Prerender all 26 routes for both locales. This fixes the blank shell, the Swedish `lang` bug, LCP render delay, and non-JS crawler visibility in one change.
4. Add a managed head component and move internal links to `Link`. Do both in the same change and verify the head has exactly one canonical after 5 navigations.
5. Add a `summary` field to notes, truncate descriptions, add a default OG image, Twitter tags, `og:type`, image dimensions, and `x-default`.
6. Add Person, WebSite, BreadcrumbList, BlogPosting, and project JSON-LD.
7. Fix image delivery: responsive `srcset`, smaller avatar, descriptive file names and alt text, and a check for the 4x to 6x bundle inflation.
8. Expand Ventures, the Notes index, and the notes themselves. Add a consulting/services page targeting commercial queries.
9. Add dates, author bylines, and an RSS feed for notes.
10. Add `site.webmanifest`, `apple-touch-icon`, `llms.txt`, and `rel="me"`.

## Verification checklist after changes

- `curl -s https://trewhitt.au/work/elezta | grep -E '<title>|description|canonical|og:image|hreflang|application/ld\\+json'` returns per-page values, not the home fallback.
- `curl -s https://trewhitt.se/work/elezta | grep '<html'` returns `lang="sv-SE"`.
- `curl -I https://trewhitt.au/no-such-page` returns `404`, not `200`.
- `curl -s https://trewhitt.au/robots.txt` returns `text/plain`, not `text/html`.
- `curl -s https://trewhitt.au/sitemap.xml` returns XML with 26 URLs and hreflang alternates.
- In Chrome: navigate home, Work, a project, Notes, a note, About, home. `document.querySelectorAll('link[rel=canonical]').length` must stay at 1. The same for `meta[name=description]` and `og:url`.
- Lighthouse mobile SEO should be 100 after `robots.txt`, but also inspect the raw HTML, because Lighthouse executes JavaScript.
- Share a project URL and a note URL in a preview debugger (LinkedIn Post Inspector, X Card Validator) and confirm the correct title, description, and image.
- Run `dx build --web --release` and compare source and bundled image sizes. Fail the build if a bundled image is more than 1.5x its source.
- Re-run the 27-route crawl and assert that every indexable route has a description between 70 and 160 characters, an `og:image`, and one canonical.

## Files referenced

- `index.html:2`, `index.html:6`, `index.html:40`
- `src/main.rs:52`, `src/main.rs:64`, `src/main.rs:72`
- `src/routes.rs:24`, `src/routes.rs:57`
- `src/components/page_meta.rs:24`
- `src/views/note.rs:27`
- `src/views/not_found.rs:25`
- `src/components/navbar.rs:47`
- `src/components/primitives.rs:103`
- `src/components/projects.rs:60`, `src/components/projects.rs:171`, `src/components/projects.rs:175`
- `src/components/hero.rs:61`
- `src/components/gallery.rs:268`
- `src/components/notes.rs:28`
- `src/data.rs:315`, `src/data.rs:456`, `src/data.rs:978`
- `Cargo.toml:10`
- `Dioxus.toml:7`
- `Caddyfile:12`
- `public/_redirects:1`
