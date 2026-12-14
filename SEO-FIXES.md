# SEO fixes applied

Date: 2026-12-14
Status: implemented and verified locally. Not committed.

The audit findings in `SEO-AUDIT.md` are addressed below except for the
remaining items listed at the end.

## 1. Prerendered HTML for every route and locale

The app is still a client-rendered Dioxus wasm bundle, but the deployment now
ships prerendered HTML.

- `scripts/prerender.py` starts a local history-fallback server, reads both
  sitemaps, renders every route in headless Chrome, rewrites the local origin
  to `trewhitt.au` / `trewhitt.se`, removes the no-JS fallback that would
  duplicate the `h1`, and writes `en/**` and `sv/**` trees plus a real
  `404.html`.
- `Dockerfile` installs Chromium and Python in the build stage, runs the
  prerender after `dx build`, and copies only the two prerendered trees into
  the final Caddy image.
- `Caddyfile` maps `trewhitt.au` and `max.trewhitt.au` to `/srv/en`, and
  `trewhitt.se` and `max.trewhitt.se` to `/srv/sv`.

Result: `curl`ing a deep URL now returns the correct title, description,
canonical, hreflang, Open Graph, Twitter, JSON-LD, and page content before any
JavaScript runs. Swedish raw HTML has `lang="sv-SE"`.

## 2. Host-specific robots and sitemaps

- `public/robots-en.txt` and `public/robots-sv.txt`
- `public/sitemap-en.xml` and `public/sitemap-sv.xml` with 28 URLs each,
  including the `/stack/rust` and `/stack/wordpress` deep dives,
  `xhtml:link` hreflang alternates, and `x-default`.
- The prerender copies them into each locale tree as `/robots.txt` and
  `/sitemap.xml`, so Caddy serves the correct host file without rewrites.
- A Rust test asserts both sitemaps contain every static route, project slug,
  and note id, and that the robots files point at the right sitemap.

## 3. Caddy hardening

- `301` for `/devwp` and `/devwp/` to `/work/devwp`.
- `301` strips trailing slashes from known pages.
- Missing assets return a plain `404` instead of the HTML shell.
- Unknown pages return HTTP `404` with the prerendered `404.html`, plus
  `X-Robots-Tag: noindex`.
- `Content-Language: en-AU` or `sv-SE` per host.
- `Cache-Control: no-cache` for HTML, one year immutable for hashed assets,
  one day for fonts, icons, robots, sitemaps, and the social image.
- `X-Content-Type-Options`, `Referrer-Policy`, and `Strict-Transport-Security`.
- Removed the dead `public/_redirects` Netlify file.

## 4. Per-page metadata

- `src/components/page_meta.rs` now truncates descriptions at 155 characters
  on a word boundary.
- Every indexable page has an `og:image`. Project pages use their desktop
  screenshot with correct 1440x900 dimensions. Other pages use the new
  `public/og-default.png` at 1200x630.
- Added `og:image:type`, `og:image:alt`, `og:image:width`, `og:image:height`.
- Added `twitter:card`, `twitter:title`, `twitter:description`,
  `twitter:image`, and `twitter:image:alt`.
- Notes use `og:type=article`. Other pages use `website`.
- Added `x-default` hreflang.
- `NotFound` suppresses canonical and hreflang and emits `noindex`.
- One robots tag per page: `noindex` for 404, otherwise
  `index,follow,max-image-preview:large`.
- Improved page titles for Work, Ventures, Notes, About, and DevWP.
- Expanded the Ventures, Notes, and Contact intros to useful descriptions.

## 5. Structured data

- `src/seo.rs` builds JSON-LD with `serde_json`.
- `Person` and `WebSite` are site-wide, with `@id`, role, portrait, GitHub and
  Ko-fi `sameAs`, Elezta `worksFor`, Osolo `affiliation`, `knowsAbout`,
  languages, country, and `areaServed`.
- `BreadcrumbList` is generated from the route path for every non-home page.
- Notes add `BlogPosting` with headline, summary, published and modified dates,
  author, publisher, canonical URL, image, and language.
- Project pages add `CreativeWork` with name, summary, URL, creator, tags, and
  language.
- Technology pages add `TechArticle` with headline, description, author,
  publisher, proficiency, and language.
- JSON-LD is rendered in the page body, so it unmounts with the route and does
  not accumulate.

## 6. Note content and freshness

- `Note` now has `summary`, `published`, and `updated` fields in both locales.
- Note meta descriptions use the summary, not the full body.
- Note pages show a `<time>` element.
- The Notes list shows each summary and date on the home page and index.

## 7. Images

- Generated `spizeak-avatar-320.avif` and `spizeak-avatar-640.avif`.
- The hero avatar now has `srcset`, `sizes="320px"`, `fetchpriority="high"`,
  and `decoding="async"`.
- Project thumbnails now use the existing mobile, tablet, and desktop
  screenshots as a `srcset`.
- The Docker build re-encodes bundled WebP at quality 82 with `cwebp` before
  prerendering. This cancels the dx asset pipeline's quality-100 re-encode,
  which had inflated a 56 KB screenshot to 349 KB.

## 8. Managed head writer

Dioxus 0.8 alpha head components append and deduplicate by `href|rel`.
Two hreflang links that share the same URL (self and `x-default`) collide, and
repeated client-side navigation accumulates canonicals.

`src/components/seo_head.rs` removes every `[data-seo]` tag and inserts the new
set on mount. `PageMeta` now sends canonical, hreflang, Open Graph, Twitter,
robots, and description tags through it. A simulated five-step SPA navigation
keeps exactly one canonical, one description, one `og:url`, and three hreflang
links at every step.

## 9. Toolbox and technology pages

The merged toolbox work turns `/notes` into a combined Toolbox page and adds
`/stack/:slug` deep dives. The SEO layer follows those routes:

- `/notes` keeps its canonical, description, and breadcrumb, and the page now
  covers the stack, technology cards, and notes.
- `/stack/rust` and `/stack/wordpress` are in both sitemaps and the prerender
  list.
- Technology pages use the longer intro as the meta description, emit
  `og:type=article`, add `BreadcrumbList`, and add `TechArticle` JSON-LD.
- The sitemap test now checks every technology slug in both locales.

## Verification

- `cargo test`: 37 passed.
- `cargo clippy --all-targets -- -D warnings`: clean.
- `caddy validate`: valid configuration.
- Final Docker image (`portfolio-web:seo-merged`, 73.1 MB):
  - 28 sitemap URLs per host, 56 pages crawled successfully.
  - every page has one description (50-155 chars), one canonical, three
    hreflang links including `x-default`, one `og:image`, one `og:url`, one
    Twitter card, one robots tag, and exactly one `h1`.
  - no local origin, `?lang=`, or `<noscript>` leaks.
  - Swedish pages have `lang="sv-SE"`; English pages have `lang="en-AU"`.
  - `robots.txt` and `sitemap.xml` match the request host.
  - `/devwp` and `/work/` return 301.
  - `/no-such-page` returns 404 with `X-Robots-Tag: noindex`, no canonical,
    and the prerendered 404 body.
  - missing assets return 404 text, not HTML.
  - `Content-Language` and cache headers are correct.
  - `og-default.png` is served as 1200x630 PNG.
- Prerender output:
  - no `127.0.0.1`, no `?lang=`, no `noscript`.
  - one `h1` per page.
  - Swedish pages have `lang="sv-SE"`.
  - home canonical is `https://trewhitt.au` without a trailing slash.
- 28-route rendered crawl (plus the 404):
  - every project has `BreadcrumbList` and `CreativeWork`.
  - every note has `og:type=article`, `BreadcrumbList`, and `BlogPosting`.
  - the 404 has `noindex` and no canonical.
- Performance trace on the prerendered Elezta page: LCP 612 ms, CLS 0.00.

## Remaining work

### Internal links still reload the document

Every internal link is a plain `<a href>`. Dioxus only intercepts clicks
through its `Link` component, so each navigation downloads and parses the
wasm bundle again. The managed head writer makes a `Link` migration safe now.

Files with internal anchors:

- `src/components/navbar.rs`
- `src/components/footer.rs`
- `src/components/primitives.rs` (`ActionLink`)
- `src/components/projects.rs`
- `src/components/notes.rs`
- `src/components/related_notes.rs`
- `src/components/breadcrumbs.rs`
- `src/components/hero.rs`
- `src/views/home.rs`
- `src/views/note.rs`

Example:

```rust
use crate::routes::Route;

Link {
    to: Route::WorkIndex {},
    class: "nav-link text-sm text-muted hover:text-ink",
    "Work"
}
```

For dynamic routes:

```rust
Link {
    to: Route::ProjectPage { slug: project.slug.to_string() },
    class: "project-row group block w-full border-b border-hairline py-10 text-left",
    // ...
}
```

After migrating, repeat the five-step SPA navigation check. Canonical counts
must stay at one.

### Content and discovery

- Expand Ventures beyond two links and add a consulting/services page targeting
  "Rust developer Sweden", "Dioxus developer", "WordPress consultant Stockholm",
  and "WooCommerce consultant Örebro".
- Add an RSS or Atom feed for notes and a `<link rel="alternate"
  type="application/rss+xml">`.
- Add `site.webmanifest` and `apple-touch-icon`.
- Add `rel="me"` to the GitHub and Ko-fi links.
- Add `llms.txt` for AI crawlers.
- Consider localizing Swedish slugs (`/arbete`, `/anteckningar`) with 301s.

### Operational checks

- Verify TLS termination and HTTP-to-HTTPS redirect at the edge. Caddy still
  listens on `:7880` without TLS.
- The Docker build now needs Chromium and takes about six minutes. The final
  image is 73.2 MB. Ensure CI has enough memory and disk for the browser.
- The prerender is a snapshot. Internal `Link` navigation will keep the
  snapshot in sync with client rendering. A full rewrite to Dioxus fullstack
  hydration would remove the client re-render after load, but the current
  output already has CLS 0 in testing.

## Files changed

- `Caddyfile`, `Dockerfile`, `README.md`, `Cargo.toml`, `Cargo.lock`
- `index.html`, `assets/tailwind.css`
- `scripts/prerender.py`
- `src/seo.rs`, `src/components/seo_head.rs`, `src/components/json_ld.rs`
- `src/components/page_meta.rs`, `src/components/hero.rs`,
  `src/components/projects.rs`, `src/components/notes.rs`,
  `src/components/mod.rs`, `src/components/elezta_architecture.rs`
- `src/data.rs`, `src/data_sv/content.rs`, `src/data_sv/mod.rs`
- `src/views/about.rs`, `src/views/devwp.rs`, `src/views/not_found.rs`,
  `src/views/note.rs`, `src/views/notes.rs`, `src/views/project.rs`,
  `src/views/ventures.rs`, `src/views/work.rs`, `src/views/toolbox.rs`,
  `src/views/technology.rs`
- New assets: `public/og-default.png`, `public/avatar-640.avif`,
  `public/robots-en.txt`, `public/robots-sv.txt`,
  `public/sitemap-en.xml`, `public/sitemap-sv.xml`,
  `assets/images/spizeak-avatar-320.avif`,
  `assets/images/spizeak-avatar-640.avif`
- Removed: `public/_redirects`
