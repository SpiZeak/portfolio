# PLAN.md - Max Trewhitt (SpiZeak) Founder Hub

Status: ready for jcode swarm execution
Source brief: `PROMPT.md`
Execution root: `/home/max/Projects/rust/portfolio`
Mode: jcode swarm, single workspace, no worktrees
Baseline verified: 2026-12-09

This file is the coordinator runbook. `PROMPT.md` is the canonical product brief. `AGENTS.md` is the canonical repo policy. If this plan and `PROMPT.md` disagree on facts or required copy, `PROMPT.md` wins.

The live jcode swarm plan is a server-side object, not this file. Use this document to create the todo phases and lanes, then keep the todo plan as the execution source of truth.

Shape: two foundation lanes, five parallel section lanes, then root-owned integration, verification, and final acceptance.

---

## 0. Coordinator Bootstrap

1. Read `PLAN.md`, `PROMPT.md`, and `AGENTS.md` before spawning anything.
2. Confirm the baseline in section 2. Do not upgrade dependencies unless the build is already broken.
3. Create the jcode todo plan from section 6 with phases in order. Worker lanes use `owner: worker`. Integration, verification, and final acceptance use `owner: self`.
4. jcode auto-spawns a worker when a worker lane becomes ready. Never spawn the same lane twice. If auto-spawn is disabled, call `swarm spawn` with `label` exactly equal to the lane name.
5. Phase barriers are hard. Do not start phase 2 until both phase 1 lanes finish and the phase 1 gate passes. Do the same for every later phase.
6. Workers cannot spawn agents. Root owns integration, conflict resolution, and final acceptance.
7. Use `swarm await_members` at each phase boundary. Stop workers that have no remaining work.
8. Do not create git commits, branches, tags, or pull requests unless the user explicitly asks in that turn.
9. Do not leave `dx serve` or other background processes running after verification. Stop what you start.
10. User-facing final summary stays under five lines.

Worker spawn prompt template:

```text
Execute lane "<lane-name>" from PLAN.md. Read PLAN.md sections 3-6 and your lane in section 7, plus PROMPT.md and the shared contracts. You own only the files listed for your lane. Do not edit another lane's files. Run the lane acceptance checks. Do not commit. Report files changed, commands/results, and any cross-lane blocker.
```

The todo lane is the source of truth. The spawn prompt is extra context only.

---

## 1. Mission

Build a complete, visually striking, high-performance personal brand and venture showcase for Max Trewhitt (`SpiZeak`) in this fresh Dioxus project.

Positioning: a Founder & Principal Engineer hub, not a job-seeker resume. It must establish authority across three pillars:

1. `SpiZeak` - systems and full-stack engineer bridging native Rust tooling and resilient web platforms.
2. `DevWP` - flagship open-source product marketed like a high-converting developer product launch.
3. `Elezta`, `Trewhitt`, `Osolo` - the commercial SaaS venture, independent studio, and senior consultancy work Max builds and leads.

The motto, attributed to Terry A. Davis, anchors the design: "An idiot admires complexity, a genius admires simplicity."

---

## 2. Verified Baseline

| Item | Verified value |
| --- | --- |
| Dioxus | `0.8.0-alpha.4` |
| `dx` | `0.8.0-alpha.4 (db54dff)` |
| Rust / Cargo | `cargo 1.100.1` |
| Target | Web WASM |
| Tailwind | v4.3.5, automatic via root `tailwind.css` -> `assets/tailwind.css` |
| Router | Currently enabled in `Cargo.toml`, not needed by this plan |
| Git | Branch `main`, no commits yet, all project files untracked |

Current template files to remove or replace:

- `src/main.rs` - replace with single-page app shell.
- `src/views/navbar.rs` - delete, this is the template layout navbar.
- `src/views/blog.rs` - delete, no blog route.
- `assets/styling/navbar.css` - delete.
- `assets/styling/blog.css` - delete.
- `assets/styling/main.css` - replace with the design system base.
- `assets/header.svg` - delete, unused template art.
- `src/components/hero.rs` - replace with the real Hero.
- `src/components/mod.rs`, `src/views/mod.rs`, `src/views/home.rs` - rewrite.
- `assets/tailwind.css` is generated. Never hand-edit it.

Keep `assets/favicon.ico`, `Cargo.lock`, `clippy.toml`, and `.gitignore`. Add generated dx directories such as `.dioxus/` to `.gitignore` only if they actually appear.

---

## 3. Locked Technical Decisions

| Area | Decision |
| --- | --- |
| Routing | Single-page document with hash anchors. No Dioxus router. Remove the `router` feature from `Cargo.toml`. |
| Nav links | Native `<a href="#devwp">` style links. Global `scroll-behavior: smooth` and `scroll-margin-top` handle section offsets. |
| Styling | Tailwind CSS v4 utilities plus a small shared global stylesheet for tokens, glass, grid/glow, dialog, focus, and motion. No per-section CSS files. |
| Icons | Inline SVG in `src/components/icons.rs`. No `lucide-dioxus`, no icon fonts, no extra crates. |
| Local assets | `asset!` macro for CSS and favicon only. No external images. |
| State | `use_signal` and `use_memo`. No deprecated `cx`, `Scope`, or `use_state`. |
| Content | All content copy, venture profiles, DevWP specs, projects, stack domains, and connect links live in strongly typed structs in `src/data.rs`. |
| Fonts | Google Fonts: Space Grotesk (display), Inter (body), JetBrains Mono (metadata). Preconnect plus `display=swap`. System fallbacks required. |
| Modal | Native `<dialog>` opened with `showModal()` through `document::eval`. Fallback to a fixed overlay with `role="dialog"` only if the dialog API misbehaves. |
| Worktrees | None. File ownership is disjoint, so isolation is unnecessary. |
| Dependencies | No new crates. No JS libraries. One tiny inline `document::eval` call for the modal is allowed. |
| Commits | None unless the user explicitly asks. |

File layout after completion:

```text
src/
  main.rs
  data.rs
  components/
    mod.rs
    icons.rs
    primitives.rs
    navbar.rs
    hero.rs
    ecosystem_map.rs
    devwp.rs
    ventures.rs
    projects.rs
    project_modal.rs
    stack_bento.rs
    footer.rs
  views/
    mod.rs
    home.rs
assets/
  favicon.ico
  favicon.svg
  tailwind.css        # generated, never edit
  styling/main.css
```

---

## 4. Visual System

Theme: "Systems Minimalism & Architectural Precision". Dark-first obsidian, hairline borders, warm rust-orange accents, emerald status indicators. Clean spacing, sharp hierarchy, zero clutter.

### 4.1 Tailwind input (`tailwind.css`)

```css
@import "tailwindcss";
@source "./src";

@theme {
  --color-void: #0a0b0e;
  --color-panel: #12141a;
  --color-raised: #171a22;
  --color-hairline: #262a33;
  --color-ink: #f4f4f5;
  --color-muted: #a1a1aa;
  --color-dim: #71717a;
  --color-rust: #f97316;
  --color-amber: #fb923c;
  --color-emerald: #10b981;

  --font-display: "Space Grotesk", ui-sans-serif, system-ui, sans-serif;
  --font-sans: "Inter", ui-sans-serif, system-ui, sans-serif;
  --font-mono: "JetBrains Mono", ui-monospace, SFMono-Regular, Menlo, monospace;

  --radius-card: 0.375rem;
  --shadow-lift: 0 24px 60px -24px rgb(0 0 0 / 0.75);
}
```

Use tokens everywhere: `bg-void`, `bg-panel`, `border-hairline`, `text-ink`, `text-muted`, `text-rust`, `font-display`, `font-mono`, `shadow-lift`. Do not add raw hex values in components except inside decorative SVG gradients.

### 4.2 Global stylesheet (`assets/styling/main.css`)

Foundation must provide:

- `:root { color-scheme: dark; }`
- `html` with smooth scrolling and `scroll-padding-top: 5.5rem`.
- `body` with `#0a0b0e` background, `#f4f4f5` text, Inter, and antialiasing. Do not hide horizontal overflow globally; let verification catch real overflow.
- `::selection` in translucent rust.
- `:focus-visible` with a 2px amber outline and 3px offset.
- `.skip-link` visually hidden until focused.
- `.page-grid` fixed subtle grid background with a radial mask.
- `.hero-glow` radial rust/amber glow, low opacity, no layout impact.
- `.glass-nav` translucent obsidian with backdrop blur, saturation, and a hairline bottom border.
- `.card-lift` with transform, border, and background transitions on hover only.
- `.text-balance` using `text-wrap: balance`.
- `.project-dialog` and `.project-dialog::backdrop` styles.
- `@keyframes fade-up` plus `.animate-fade-up`.
- `@media (prefers-reduced-motion: reduce)` disabling smooth scroll, transitions, and animations.
- A terminal-window helper if useful, or let `devwp.rs` compose it with utilities.

### 4.3 Typography and rhythm

- Display headings: `font-display`, tight tracking, `text-balance`, sizes from `text-4xl` to `text-7xl` on ultrawide.
- Body: `font-sans`, 16px base, 1.6-1.7 line height, muted color for intros.
- Metadata: `font-mono`, 11-13px, uppercase tracking, muted or accent.
- Section labels: `01 / Flagship product` style, mono, rust.
- Section padding: `py-24` mobile, `py-32` desktop. Page gutters: `px-6 sm:px-8 lg:px-12`.
- Max content width: `max-w-[1200px]`. Hero can use `max-w-[1320px]` for the map.
- Card radius: `rounded-card` or `rounded-sm`. Avoid oversized pill cards. Pills are reserved for tags and service buttons.
- One h1 per page, one h2 per section, h3 for cards.

### 4.4 Motion

- 150-250ms ease-out transitions on transform, opacity, border-color, and background-color.
- No continuous animation. No layout-shifting hover effects.
- Entrance animation only on first paint for hero and section headers.
- All motion must be disabled under reduced motion.
- Prefer CSS-only. No scroll listeners.

---

## 5. Data Contract (`src/data.rs`)

This is the shared interface. Foundation-data must implement it exactly, with all content populated. Section workers code against it and never edit it.

```rust
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Link {
    pub label: &'static str,
    pub href: &'static str,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct NavLink {
    pub label: &'static str,
    pub href: &'static str,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct ProofMetric {
    pub value: &'static str,
    pub label: &'static str,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct SectionCopy {
    pub id: &'static str,
    pub index: &'static str,
    pub eyebrow: &'static str,
    pub title: &'static str,
    pub intro: &'static str,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Accent {
    Rust,
    Emerald,
    Amber,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct EcosystemNode {
    pub id: &'static str,
    pub label: &'static str,
    pub kicker: &'static str,
    pub description: &'static str,
    pub evidence: &'static [&'static str],
    pub link: Link,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Product {
    pub name: &'static str,
    pub tagline: &'static str,
    pub description: &'static str,
    pub repo_url: &'static str,
    pub releases_url: &'static str,
    pub star_cta: &'static str,
    pub download_cta: &'static str,
    pub badges: &'static [&'static str],
    pub stack: &'static [&'static str],
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct DevWpService {
    pub id: &'static str,
    pub name: &'static str,
    pub role: &'static str,
    pub description: &'static str,
    pub bullets: &'static [&'static str],
    pub meta: &'static str,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Venture {
    pub name: &'static str,
    pub role: &'static str,
    pub summary: &'static str,
    pub bullets: &'static [&'static str],
    pub tags: &'static [&'static str],
    pub links: &'static [Link],
    pub accent: Accent,
    pub monogram: &'static str,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ProjectCategory {
    All,
    RustSystems,
    WebTooling,
    OpenSource,
}

impl ProjectCategory {
    pub const FILTERS: &'static [Self] = &[
        Self::All,
        Self::RustSystems,
        Self::WebTooling,
        Self::OpenSource,
    ];

    pub const fn label(self) -> &'static str {
        match self {
            Self::All => "All",
            Self::RustSystems => "Rust & Systems",
            Self::WebTooling => "Web & Tooling",
            Self::OpenSource => "Open Source",
        }
    }

    pub fn matches(self, project: &Project) -> bool {
        self == Self::All || project.categories.contains(&self)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Project {
    pub slug: &'static str,
    pub title: &'static str,
    pub subtitle: &'static str,
    pub status: &'static str,
    pub categories: &'static [ProjectCategory],
    pub summary: &'static str,
    pub tags: &'static [&'static str],
    pub problem: &'static str,
    pub solution: &'static str,
    pub highlights: &'static [&'static str],
    pub links: &'static [Link],
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct StackDomain {
    pub title: &'static str,
    pub kicker: &'static str,
    pub description: &'static str,
    pub items: &'static [&'static str],
    pub accent: Accent,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct ConnectLink {
    pub label: &'static str,
    pub href: &'static str,
    pub handle: &'static str,
    pub description: &'static str,
    pub accent: Accent,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct UiCopy {
    pub skip_to_content: &'static str,
    pub open_menu: &'static str,
    pub close_menu: &'static str,
    pub view_project: &'static str,
    pub close_dialog: &'static str,
    pub problem: &'static str,
    pub solution: &'static str,
    pub highlights: &'static str,
    pub links: &'static str,
    pub filter_label: &'static str,
    pub ecosystem_hint: &'static str,
    pub stack_hint: &'static str,
    pub selected_label: &'static str,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Site {
    pub name: &'static str,
    pub handle: &'static str,
    pub role: &'static str,
    pub headline: &'static str,
    pub subheadline: &'static str,
    pub motto: &'static str,
    pub motto_author: &'static str,
    pub footer_note: &'static str,
    pub github_url: &'static str,
    pub website_url: &'static str,
    pub github_cta: &'static str,
}
```

Required public constants, each defined with a populated value:

- `SITE: Site`
- `NAV_LINKS: &[NavLink]`
- `HERO_CTAS: &[Link]`
- `PROOF_METRICS: &[ProofMetric]`
- `ECOSYSTEM_NODES: &[EcosystemNode]`
- `DEVWP: Product`
- `DEVWP_SERVICES: &[DevWpService]`
- `VENTURES: &[Venture]`
- `PROJECTS: &[Project]`
- `STACK_DOMAINS: &[StackDomain]`
- `CONNECT_LINKS: &[ConnectLink]`
- `UI: UiCopy`
- `DEVWP_SECTION: SectionCopy`
- `VENTURES_SECTION: SectionCopy`
- `PROJECTS_SECTION: SectionCopy`
- `STACK_SECTION: SectionCopy`
- `CONNECT_SECTION: SectionCopy`

### 5.1 Locked copy and facts

Hero headline, exact:

> Building lean software—from native Rust developer tools to commercial SaaS.

Hero subheadline, exact:

> Systems & Full-Stack Engineer. Co-founder of Elezta, creator of DevWP, and architect behind mission-critical web platforms.

Footer note, exact:

> Max Trewhitt (SpiZeak) • Built in Rust & Dioxus.

Hero CTAs: `Explore DevWP` -> `#devwp`, `Ventures & Work` -> `#ventures`.

Proof strip: render these four credibility items with the exact labels from `PROMPT.md`: `34 DevWP Releases`, `Upstream rust-analyzer Contributor`, `8+ Years Production Architecture`, `600+ Multisite Scale`. A large value plus a smaller label is fine as long as the combined wording is exact.

Nav links: `DevWP` -> `#devwp`, `Ventures` -> `#ventures`, `Projects` -> `#projects`, `Stack` -> `#stack`, `Connect` -> `#connect`. Brand links to `#top`.

Section IDs and copy:

| Const | ID | Index | Eyebrow | Title |
| --- | --- | --- | --- | --- |
| `DEVWP_SECTION` | `devwp` | `01` | `Flagship product` | `Native local WordPress, without the drag.` |
| `VENTURES_SECTION` | `ventures` | `02` | `Organizations` | `Built to ship, not to pitch.` |
| `PROJECTS_SECTION` | `projects` | `03` | `Selected work` | `Systems, tools, and upstream contributions.` |
| `STACK_SECTION` | `stack` | `04` | `Capabilities` | `Depth where it matters.` |
| `CONNECT_SECTION` | `connect` | `05` | `Connect` | `Build something worth maintaining.` |

Data worker writes the intros and supporting copy in the same direct, technical, non-hype voice. No lorem ipsum, no invented metrics, no invented URLs, no fake client names.

### 5.2 Ecosystem nodes

Three nodes plus the center brand:

1. `Native Rust & Linux` - kicker `Systems`; desktop tooling, embedded firmware, Linux-first workflows; evidence `DevWP`, `Embassy / Ariel OS`, `rust-analyzer`; link GitHub profile.
2. `Commercial SaaS` - kicker `Product`; Elezta quoting, work orders, supplier catalogs, Swish/Stripe invoicing; evidence `Elezta`, `B2B SaaS`, `Swish / Stripe`; link `https://elezta.se`.
3. `Enterprise Web` - kicker `Platform`; high-traffic WordPress, Bedrock/Sage, 600+ site multisite; evidence `Roots Bedrock`, `WooCommerce`, `Multisite`; link `https://trewhitt.au`.

Center label: `SpiZeak`. Keep node ids stable and lowercase.

### 5.3 DevWP product data

Facts:

- Product: DevWP, a fast native desktop local WordPress manager.
- A single Rust binary built with Dioxus desktop.
- Drives the Docker Engine API through Bollard, with no Docker CLI dependency.
- Runs FrankenPHP (Caddy + embedded PHP), MariaDB, Redis, and Mailpit.
- Positioned against bloated local WordPress environments, with fast, isolated local sites.
- Repository: `https://github.com/SpiZeak/DevWP`
- Releases: `https://github.com/SpiZeak/DevWP/releases`
- Badges: `v0.15.0`, `MIT License`, `Pure Rust + Dioxus`, `Cross-Platform Desktop`, `CLI + GUI`.
- CTAs: `Star on GitHub`, `Download Latest Release`.

Six services, in this order:

1. `Dioxus + Rust Core`
2. `Docker Engine API`
3. `FrankenPHP`
4. `MariaDB`
5. `Redis`
6. `Mailpit`

Each service gets a short role, a two-sentence description, three implementation bullets, and a technical meta line such as image or port. Explain how DevWP orchestrates each layer cleanly. Do not claim features outside the brief.

### 5.4 Ventures

1. `Elezta`
   - Role: `Co-Founder & Lead Engineer`
   - Commercial B2B SaaS for electrical contractors.
   - Streamlines quoting, work orders, supplier catalogs, and Swish/Stripe invoicing.
   - Links: `https://elezta.se` (marketing), `https://app.elezta.se` (SaaS app).
   - Monogram `E`, accent rust.
2. `Trewhitt`
   - Role: `A grouping name for my creations`
   - English site at `https://trewhitt.au`; Swedish site at `https://trewhitt.se`.
   - Link: `https://trewhitt.au`.
   - Monogram `T`, accent emerald.
3. `Osolo`
   - Role: `Senior Web Developer & Consultant`
   - 8+ years architecting and scaling high-traffic digital platforms, membership organizations, and large WordPress/WooCommerce ecosystems.
   - No URL specified in the brief. Do not invent one.
   - Monogram `O`, accent amber.

Each venture: 2-3 bullets, 3-4 tags, links exactly as listed.

### 5.5 Projects

Four projects. Categories are `RustSystems`, `WebTooling`, `OpenSource`. Every project must also match `All` through the filter method.

1. `DevWP`
   - Title: `DevWP`
   - Subtitle: `Native desktop local WordPress manager`
   - Categories: `RustSystems`, `OpenSource`
   - Tags: `Rust`, `Dioxus`, `FrankenPHP`, `Docker`
   - Links: repo and releases.
2. `Upstream Rust`
   - Title: `Upstream Rust`
   - Subtitle: `rust-lang/rust-analyzer contributions`
   - Categories: `RustSystems`, `OpenSource`
   - Tags: `Rust`, `rust-analyzer`, `Developer tooling`
   - Link: `https://github.com/rust-lang/rust-analyzer`
   - Describe merged pull requests improving the official Rust language server. Do not invent PR numbers.
3. `Embedded Rust & Hardware Systems`
   - Title: `Embedded Rust & Hardware Systems`
   - Subtitle: `Bare-metal firmware for Nordic silicon`
   - Categories: `RustSystems`
   - Tags: `Embassy`, `Ariel OS`, `nRF54L15`, `nRF52840`
   - Link: GitHub profile.
4. `Enterprise WordPress & Multisite Tooling`
   - Title: `Enterprise WordPress & Multisite Tooling`
   - Subtitle: `Bedrock, Sage, and 600+ site networks`
   - Categories: `WebTooling`, `OpenSource`
   - Tags: `Bedrock`, `Sage`, `Multisite`, `press-wind-helpers`, `avif-express`, `zola-tailwind`
   - Link: GitHub profile.
   - Describe large-scale Bedrock/Sage architectures, 600+ site multisite networks, and open-source utilities.

Each project needs: a one-line summary, a problem paragraph, a solution paragraph, three architecture or outcome highlights, and 1-2 links. Use a short factual status such as `Open source`, `Upstream`, `Active R&D`, or `Production`. No fake dates, companies, PR numbers, or dollar outcomes.

### 5.6 Stack domains

Four cards, no percentage bars:

1. `Systems & Native` - `Rust`, `Tauri`, `Dioxus`, `Embassy`, `Probe-rs`; accent rust; kicker `Low level`.
2. `Product & Frontend` - `TypeScript`, `React`, `Vite`, `Next.js`, `Bun`, `Tailwind CSS`; accent amber; kicker `Interface`.
3. `Platform & Backend` - `PHP 8.x`, `Roots Bedrock & Sage`, `WooCommerce`, `MySQL / MariaDB`, `Redis`; accent emerald; kicker `Server`.
4. `Infrastructure & Linux` - `EndeavourOS`, `Docker`, `Nginx`, `Ubuntu Server`, `Cloudflare`, `GitLab CI`; accent rust; kicker `Runtime`.

### 5.7 Connect links

Five links, exact URLs:

| Label | URL | Handle |
| --- | --- | --- |
| GitHub | `https://github.com/SpiZeak` | `@SpiZeak` |
| Website | `https://trewhitt.au` | `trewhitt.au` |
| Elezta | `https://elezta.se` | `elezta.se` |
| Elezta App | `https://app.elezta.se` | `app.elezta.se` |
| DevWP | `https://github.com/SpiZeak/DevWP` | `SpiZeak/DevWP` |

Each gets a short description. No email address unless provided later.

The site has English and Swedish builds. English is canonical at
`https://trewhitt.au` with `https://max.trewhitt.au` as an alias. Swedish is at
`https://trewhitt.se` with `https://max.trewhitt.se` as an alias.

---

## 6. Lane Manifest

Phases execute in order. Lanes in the same phase run in parallel.

| Phase | Lane | Owner | Depends on | Primary files |
| --- | --- | --- | --- | --- |
| 1 | `foundation-shell` | worker | none | `Cargo.toml`, `Dioxus.toml`, `tailwind.css`, `assets/styling/main.css`, `assets/favicon.svg`, `src/main.rs`, `src/views/*`, `src/components/mod.rs`, `primitives.rs`, `icons.rs`, component stubs |
| 1 | `foundation-data` | worker | none | `src/data.rs` |
| 2 | `section-nav-hero` | worker | both phase 1 lanes | `src/components/navbar.rs`, `hero.rs`, `ecosystem_map.rs` |
| 2 | `section-devwp` | worker | both phase 1 lanes | `src/components/devwp.rs` |
| 2 | `section-ventures` | worker | both phase 1 lanes | `src/components/ventures.rs` |
| 2 | `section-projects` | worker | both phase 1 lanes | `src/components/projects.rs`, `project_modal.rs` |
| 2 | `section-stack-footer` | worker | both phase 1 lanes | `src/components/stack_bento.rs`, `footer.rs` |
| 3 | `integration` | self | all phase 2 lanes | integration fixes across app shell, copy, and shared files |
| 4 | `verification` | self | integration | browser, accessibility, performance, and responsive verification |
| 5 | `final-acceptance` | self | verification | final static gate, release build, checklist |

Dependency graph:

```mermaid
flowchart TB
  FS[foundation-shell] --> P2[5 section lanes in parallel]
  FD[foundation-data] --> P2
  P2 --> INT[integration]
  INT --> VER[verification]
  VER --> FINAL[final acceptance]
```

File ownership rules:

- A worker may edit only the files listed for its lane.
- `PROMPT.md`, `PLAN.md`, `AGENTS.md`, `src/data.rs` (outside foundation-data), `primitives.rs`, `icons.rs`, `main.css`, `tailwind.css`, and `mod.rs` are read-only outside their owner.
- Section workers must not edit `src/data.rs`, `src/components/mod.rs`, `src/main.rs`, `src/views/*`, global CSS, or `Cargo.toml`.
- Unique decorative SVG paths may be inline in the owning component file. Shared icons must come from `icons.rs`.
- If a shared contract is missing, DM the coordinator with the exact field or helper needed. Do not patch another lane's file.
- Do not add dependencies. Do not run repo-wide `cargo fmt` during parallel phases. Format owned files with `rustfmt` and let integration run `cargo fmt --all`.
- Concurrent `cargo check` calls may block on the target lock. That is expected. If a check fails in a file you do not own, retry once after the other lane lands, then report it.

### 6.1 Todo Seed

Use these item names when creating the todo plan. Items within a lane run in order. Names must be globally unique.

| Phase | Lane | Items |
| --- | --- | --- |
| 1 | `foundation-shell` | `Scaffold app shell and design system`; `Create component stubs and module exports` |
| 1 | `foundation-data` | `Implement data contract and content` |
| 2 | `section-nav-hero` | `Build navbar and hero`; `Build interactive ecosystem map` |
| 2 | `section-devwp` | `Build DevWP product spotlight` |
| 2 | `section-ventures` | `Build ventures showcase` |
| 2 | `section-projects` | `Build projects grid and modal` |
| 2 | `section-stack-footer` | `Build stack bento`; `Build connect footer` |
| 3 | `integration` | `Integrate sections and remove template code`; `Run static build gate` |
| 4 | `verification` | `Run responsive, interaction, accessibility, and performance verification` |
| 5 | `final-acceptance` | `Run final static gate and release build`; `Confirm definition of done` |

---

## 7. Phase and Lane Tasks

### Phase 1: Foundation

Both lanes start in parallel. Phase 1 gate runs only after both finish.

#### Lane `foundation-shell`

Goal: make the app shell, design system, and component stubs compile, with no router and no template leftovers.

Tasks:

1. Read `PROMPT.md`, `PLAN.md`, current `src/`, `Cargo.toml`, `Dioxus.toml`, and `tailwind.css`.
2. Update `Cargo.toml`: remove the `router` feature from the `dioxus` dependency. Keep the existing `web`, `desktop`, and `mobile` feature structure. Allow `Cargo.lock` to update.
3. Update `Dioxus.toml`: set the web app title to `Max Trewhitt (SpiZeak) | Founder & Principal Engineer`. Keep the asset config clean.
4. Write `tailwind.css` exactly as specified in section 4.1. Add `@source "./src";` so Tailwind always scans the Rust sources.
5. Write `assets/styling/main.css` with every shared class in section 4.2. Replace the template styles entirely.
6. Create `assets/favicon.svg`: simple obsidian square with an `MT` monogram in rust and a hairline border. Keep `favicon.ico` as a fallback.
7. Write `src/components/icons.rs`: a 24x24 stroke icon component with `currentColor`, `aria-hidden`, and a stable enum. Minimum icons: `Github`, `ArrowUpRight`, `ArrowRight`, `Download`, `Star`, `Menu`, `Close`, `Check`, `Terminal`, `Cpu`, `Layers`, `Database`, `Server`, `Globe`, `Box`, `Cloud`, `GitBranch`, `Code`, `Shield`, `Wrench`, `Zap`, `ExternalLink`, `ChevronRight`.
8. Write `src/components/primitives.rs`:
   - `SectionHeader` with index, eyebrow, title, and intro.
   - `ActionLink` with primary, secondary, and ghost variants. Internal hash links must not open a new tab. External links use `target="_blank"` and `rel="noopener noreferrer"`.
   - `Tag` for mono chips.
   - `StatusDot` for emerald, rust, and amber status accents.
   - Small helpers for mapping `Accent` to text, border, and background classes.
   - Use owned `String` props where props are required. No borrowed prop types.
9. Write `src/main.rs`:
   - Keep `mod components;`, `mod data;`, `mod views;`.
   - Remove the `Route` enum and all router imports.
   - `App` renders the skip link, document head links and meta, `Navbar`, `main { Home {} }`, and `Footer`.
   - Add `document::Link` for the favicon SVG and the ICO fallback, generated Tailwind CSS, then main CSS, in that order.
   - Add Google Fonts preconnect, gstatic preconnect with `crossorigin`, and the font stylesheet.
   - Add `document::Meta` for description, `theme-color`, `og:title`, `og:description`, `og:type`, and `og:url`.
10. Write `src/views/mod.rs` and `src/views/home.rs`. `Home` composes `Hero`, `DevWpSpotlight`, `VenturesSection`, `ProjectsGrid`, and `StackBento` in that order. `App` wraps `Home` in `<main id="content">`; `Home` must not render another main element. The page cannot use `id="main"` because Dioxus mounts the app into `<div id="main">`.
11. Rewrite `src/components/mod.rs` with module declarations and re-exports for all planned components. Declare `ecosystem_map` and `project_modal` as internal modules.
12. Create compiling stubs for every section file:
    - `navbar.rs` -> `Navbar`
    - `hero.rs` -> `Hero`
    - `ecosystem_map.rs` -> `EcosystemMap`
    - `devwp.rs` -> `DevWpSpotlight`
    - `ventures.rs` -> `VenturesSection`
    - `projects.rs` -> `ProjectsGrid`
    - `project_modal.rs` -> `ProjectModal`
    - `stack_bento.rs` -> `StackBento`
    - `footer.rs` -> `Footer`
    Each stub returns a semantic placeholder element with the right component name. Section workers replace the body, not the export.
13. Delete `src/views/blog.rs`, `src/views/navbar.rs`, `assets/styling/blog.css`, `assets/styling/navbar.css`, and `assets/header.svg`.
14. Format owned Rust files with `rustfmt`. Run `cargo check`. A missing `src/data.rs` or a dead-code warning from the unfinished data module is acceptable only at this phase boundary. Report every warning.
15. Do not add blanket `#![allow(dead_code)]` or `#![allow(unused)]`. Temporary phase-1 warnings must be gone by integration.

Acceptance:

- `Cargo.toml` has no router feature reference.
- No `Route`, `Router`, `Link { to: ... }`, `use_state`, `cx`, or `Scope` remain.
- `src/components/mod.rs` declares every planned module and compiles with stubs.
- `tailwind.css` contains the tokens and `@source` directive.
- `main.css` contains no template `#hero`, `#links`, `#navbar`, or `#blog` rules.
- All asset paths resolve.
- Phase gate: after `foundation-data` lands, `cargo check` exits 0.

#### Lane `foundation-data`

Goal: implement the complete `src/data.rs` contract with accurate content.

Tasks:

1. Read `PROMPT.md` and section 5 of this plan. Treat `PROMPT.md` as canonical for facts and copy.
2. Create `src/data.rs` with the structs, enum, impl, constants, and fields in section 5. Fill every constant.
3. Keep all public item names exactly as specified. Section workers code against them.
4. Use static slices for nested data. No `Vec`, no runtime allocation, no `String` fields.
5. Fill the three ecosystem nodes, six DevWP services, three ventures, four projects, four stack domains, five connect links, proof metrics, nav links, hero CTAs, section copy, and UI labels.
6. Write clear, technical copy in the voice of a founder-engineer. Short sentences. No hype adjectives. No invented URLs, client names, dates, PR numbers, or revenue claims.
7. Ensure every project category is valid and every project has at least one category. DevWP and rust-analyzer must match both `RustSystems` and `OpenSource`. Embedded Rust must match `RustSystems`. Enterprise WordPress must match `WebTooling` and `OpenSource`.
8. Ensure the Elezta venture has both links and the Osolo venture has an empty links slice.
9. Format with `rustfmt src/data.rs`. Run `cargo check` if the shell is ready. If another lane's file is mid-flight, report that instead of editing it.
10. Do not edit `main.rs`, component files, global CSS, or config. Do not add `data` module declarations, foundation-shell owns that.

Acceptance:

- Every required public constant exists and is non-empty except `VENTURES[2].links`, which is intentionally empty.
- `SITE.headline`, `SITE.subheadline`, and `SITE.footer_note` match the locked copy exactly.
- All URLs match section 5 and `PROMPT.md`.
- No `TODO`, `lorem`, placeholder names, or unverified links.
- `rustfmt --check src/data.rs` passes.
- Phase gate: `cargo check` exits 0 after both phase 1 lanes land.

### Phase 1 Gate (coordinator)

1. Wait for both workers.
2. Read both reports and inspect the file tree.
3. Run `cargo check`. Resolve only integration-level issues, not design work.
4. Confirm zero router references and no template CSS selectors.
5. If the only failures are trivial wiring issues, root may fix them before phase 2. Do not rewrite section stubs.
6. Stop the phase 1 workers if they are idle.

### Phase 2: Section Implementation

All five lanes run in parallel. Each worker reads `src/data.rs`, `src/components/primitives.rs`, `src/components/icons.rs`, `tailwind.css`, and `assets/styling/main.css` before coding.

Shared rules for every section lane:

- Edit only the files owned by your lane.
- Use `data.rs` constants for content. Do not hardcode marketing copy.
- Use `SectionHeader`, `ActionLink`, `Tag`, `StatusDot`, and `Icon` instead of duplicating those patterns.
- External links must use `target="_blank"` and `rel="noopener noreferrer"`.
- Use semantic HTML. One h2 per section. Do not add another h1.
- Add `id` and `scroll-mt-24` to the section root. Use the exact anchor ids from section 5.
- Use `aria-pressed` for selection buttons and `aria-live="polite"` for dynamic detail panels.
- Mobile first. Verify layouts at small widths mentally and with responsive utility classes.
- No new global CSS. No hardcoded colors outside SVG gradients. No new dependencies.
- Run `cargo check` after edits. Report cross-lane errors without editing other files.
- Report the exact exported component names at completion.

#### Lane `section-nav-hero`

Owns: `src/components/navbar.rs`, `src/components/hero.rs`, `src/components/ecosystem_map.rs`.

Navbar tasks:

1. Use a `<header>` containing `<nav aria-label="Primary">`. Fixed top, full width, `z-50`, `glass-nav`, 72px height, hairline bottom border.
2. Inner container `max-w-[1200px]`, horizontal padding, brand on the left, desktop nav in the center or right, GitHub CTA on the right.
3. Brand: `MT` monogram block with rust border, `Max Trewhitt` in display type, `@SpiZeak` in mono muted type. Link to `#top`.
4. Desktop nav: links from `NAV_LINKS`. Hover color transitions. No active-section tracking.
5. GitHub CTA: icon plus label from `SITE.github_cta`, opens `SITE.github_url` in a new tab.
6. Mobile: hamburger button with `Menu` or `Close` icon, `aria-expanded`, `aria-controls="mobile-nav"`, accessible label from `UI.open_menu` / `UI.close_menu`. Panel below the header with nav links and GitHub CTA. Close on link click and Escape. No scroll lock.
7. Skip link lives in `App`, not here.

Hero tasks:

1. `<section id="top">` with generous top padding for the fixed navbar, background `page-grid` and `hero-glow` layers, and an overflow-hidden root.
2. Eyebrow: mono, emerald status dot, `Founder & Principal Engineer`.
3. One `h1` with `SITE.headline`, `font-display`, tight tracking, balanced text, rust accent on the key phrase if it reads naturally.
4. Subheadline from `SITE.subheadline`, max width, muted text.
5. CTA row from `HERO_CTAS`: first primary (rust), second secondary (hairline border). Links are hash anchors.
6. Small motto blockquote from `SITE.motto`, attributed with `SITE.motto_author`, mono or italic, subdued, not competing with the headline.
7. Right column: `EcosystemMap` on desktop, below the copy on mobile.
8. Proof strip below both columns: four metrics from `PROOF_METRICS`, hairline separators, mono values, muted labels. Two columns mobile, four desktop.
9. Entrance animation with staggered `animate-fade-up` delays. No scroll listeners.

Ecosystem map tasks:

1. Interactive SVG or HTML nodes for `ECOSYSTEM_NODES` plus a center `SpiZeak` node.
2. `use_signal(|| 0usize)` for the selected node. Click and keyboard activation update the detail panel.
3. Selected node gets a rust border, brighter connector, and an emerald status dot. Non-selected nodes stay muted.
4. Detail panel shows label, kicker, description, evidence tags, and the node link. Use `aria-live="polite"` and `UI.selected_label` in the announced status text.
5. Desktop: radial layout with three labeled nodes and dashed connector paths. Mobile: stacked buttons plus the same detail panel; the SVG map may be hidden on very small screens.
6. Include `UI.ecosystem_hint` as a small mono hint.
7. Use `ActionLink` or a compact arrow link for the node link. External links open in a new tab.

Acceptance:

- Navbar remains usable at 360px, 768px, and 1440px.
- Mobile menu opens, closes, and marks `aria-expanded` correctly.
- Every nav link scrolls to the correct section with the fixed-header offset.
- Hero headline and subheadline are exact.
- Ecosystem nodes work by mouse and keyboard, and the detail panel updates.
- No horizontal overflow from the map at 360px.

#### Lane `section-devwp`

Owns: `src/components/devwp.rs`.

Tasks:

1. `<section id="devwp">` with `bg-panel/40`, top and bottom hairline borders, and generous padding.
2. Left column: `SectionHeader` from `DEVWP_SECTION`, product tagline, description, stack chips from `DEVWP.stack`, badge row from `DEVWP.badges`, and CTA row:
   - `Star on GitHub` -> `DEVWP.repo_url`.
   - `Download Latest Release` -> `DEVWP.releases_url`.
3. Right column: a product-grade terminal/window mockup. Header with three dots, a `devwp` label, and an emerald `running` status. Body contains the service explorer.
4. Service pills from `DEVWP_SERVICES`: six buttons, two columns on small screens, three on larger. Each pill shows an icon, service name, and a tiny role label. `aria-pressed` reflects selection.
5. `use_signal(|| 0usize)` for the selected service. Preview panel updates on click and keyboard.
6. Preview panel: role, description, three bullets with check icons, and the technical `meta` line in mono. Use `aria-live="polite"` and `UI.selected_label` in the announced status text.
7. Add `UI.stack_hint` as a small hint under the pills.
8. Selected pill uses rust or emerald accent. Unselected pills use hairline borders and muted text.
9. Mobile: copy first, explorer second. Pills wrap cleanly. No fixed heights that clip content.
10. Use `shadow-lift` and a subtle rust glow for product weight.

Acceptance:

- All six services render in the specified order.
- Pills update the preview panel without layout shift.
- Badges and CTAs match the brief exactly.
- Repo and release URLs are exact and open in a new tab.
- Section works at 360px and 1440px without clipped terminal content.

#### Lane `section-ventures`

Owns: `src/components/ventures.rs`.

Tasks:

1. `<section id="ventures">` with `SectionHeader` from `VENTURES_SECTION`.
2. Three-column grid on desktop, single column on mobile. Equal visual weight.
3. Each card:
   - 1px top accent line in the venture accent.
   - Large monogram in display type, low opacity, top right.
   - Name, role in mono accent, summary, 2-3 bullets with check icons, tags, and links.
4. Elezta card shows both `elezta.se` and `app.elezta.se` links. Make the distinction clear with labels such as `Marketing site` and `SaaS app`.
5. Trewhitt card shows the website link. Osolo has no link and should not render an empty link row.
6. Hover: border accent, slight lift, no layout shift.
7. Use `card-lift` and `shadow-lift` sparingly.

Acceptance:

- All three ventures and exact roles render.
- Elezta has two distinct links, Trewhitt has one, Osolo has none.
- Tags and bullets are accurate and not invented.
- Cards stack cleanly at 360px and sit in three columns at 1024px.

#### Lane `section-projects`

Owns: `src/components/projects.rs`, `src/components/project_modal.rs`.

Tasks:

1. `<section id="projects">` with `SectionHeader` from `PROJECTS_SECTION`.
2. Filter row from `ProjectCategory::FILTERS`. `use_signal(|| ProjectCategory::All)`. Buttons show the category label and count. `aria-pressed` reflects the active filter.
3. `use_memo` for the filtered project list. Every filter must produce at least one project.
4. Grid: one column mobile, two columns `md+`. Each card is a `<button>` with `aria-haspopup="dialog"`, accessible label from `UI.view_project` plus the project title, and a text-left layout.
5. Card content: status, title, subtitle, summary, tags, and an arrow icon. Hover border and slight lift.
6. `use_signal(|| None::<Project>)` for the selected project. Clicking a card sets it.
7. Render `ProjectModal` when a project is selected. Pass the `Project` by value and an `EventHandler` that clears the selection.
8. `ProjectModal` uses a native `<dialog>` with:
   - `showModal()` in `use_effect` via `document::eval`.
   - `aria-labelledby` pointing at the title.
   - Close button with `UI.close_dialog`, `autofocus`.
   - Escape handled by `oncancel`, which clears the selection.
   - Backdrop click close via an inner content `onclick` that stops propagation and a dialog `onclick` that closes.
   - Scrollable content with `max-h-[85dvh]`.
9. Modal content: title, subtitle, status, tags, problem, solution, highlights, and links. Use `UI.problem`, `UI.solution`, `UI.highlights`, `UI.links`.
10. On close, clear the selection. If native dialog focus return is unreliable, focus falls back to the document body. Do not add a custom JS focus trap.
11. If `<dialog>` or `showModal()` fails in the target browser, implement the fallback fixed overlay with `role="dialog"`, `aria-modal="true"`, Escape close, and backdrop close. Keep the same visual design.

Acceptance:

- All four projects render under `All`.
- Each filter shows the correct subset.
- Filter buttons expose `aria-pressed`.
- Cards open the modal by mouse and keyboard.
- Modal closes via close button, Escape, and backdrop.
- Modal content is scrollable on mobile and does not clip.
- No console errors from dialog handling.

#### Lane `section-stack-footer`

Owns: `src/components/stack_bento.rs`, `src/components/footer.rs`.

Stack tasks:

1. `<section id="stack">` with `SectionHeader` from `STACK_SECTION`.
2. Bento grid on `lg`: 12 columns. Systems spans 7, Product spans 5, Platform spans 5, Infrastructure spans 7. Two columns on `md`, one on mobile.
3. Each card: icon in an accent box, mono kicker, title, description, and a wrapped list of mono chips from `StackDomain.items`.
4. No percentage bars, no ratings, no arbitrary scores.
5. Hover: accent border and subtle background shift.
6. Cards must have equal visual weight even when item counts differ. Use flex column and `mt-auto` for chip rows if needed.

Footer tasks:

1. `<footer id="connect">` with `SectionHeader` from `CONNECT_SECTION` and a top hairline border.
2. Lead paragraph from the section intro: open to open-source collaboration, venture conversations, and select consulting.
3. Primary outbound action: GitHub profile link using `ActionLink` primary.
4. Five connect cards from `CONNECT_LINKS`: label, handle, description, arrow icon. Two columns mobile, five columns desktop or a 2/3 split that remains readable.
5. Each card is an external link with `target="_blank"` and `rel="noopener noreferrer"`.
6. Bottom bar: monogram, `SITE.footer_note`, and a small `Built with Dioxus + Tailwind` metadata line if it fits without clutter.
7. Optional motto blockquote from `SITE.motto`, attributed to `SITE.motto_author`, subdued.
8. No email address, contact form, or invented channel.

Acceptance:

- All four stack domains and exact items render.
- Bento spans work at 768px, 1024px, and 1440px.
- All five connect links and exact URLs render.
- Footer note matches the locked copy exactly.
- No empty link cards and no invented contact methods.

### Phase 2 Gate (coordinator)

1. Wait for all five workers.
2. Run `cargo check` and review the output. Fix only integration-level issues.
3. Confirm every section export matches the expected name.
4. Confirm every section root has the correct id and `scroll-mt-24`.
5. Confirm no worker edited a shared file outside its lane. If a conflict occurred, resolve it yourself before integration.
6. Stop idle section workers.

### Phase 3: Integration and Hardening

Owner: root (`self`).

Tasks:

1. Read every source file end to end. Do not rely on worker summaries.
2. Assemble `Home` in the final order: `Hero`, `DevWpSpotlight`, `VenturesSection`, `ProjectsGrid`, `StackBento`. `Footer` stays in `App`.
3. Verify the final document structure: skip link -> navbar -> `main#content` -> footer.
4. Audit every user-facing string. Content copy must come from `data.rs` or `UI`. Move any hardcoded marketing copy into `data.rs`. Small component-only microcopy may stay if it is not content.
5. Remove all stubs, placeholder comments, dead code, unused imports, and any temporary allowances.
6. Remove any remaining template references, template CSS, `header.svg`, blog routes, and demo links.
7. Check semantic structure: one h1, section h2s, card h3s, no skipped heading levels.
8. Check all anchors: `#top`, `#devwp`, `#ventures`, `#projects`, `#stack`, `#connect`. Ensure `scroll-mt` or `scroll-padding` handles the fixed navbar.
9. Check all external links against section 5. No invented URLs. All external links use `target="_blank"` and `rel="noopener noreferrer"`.
10. Check the head: title, description, theme-color, Open Graph tags, favicon SVG, font preconnects, stylesheet order. Link Tailwind first, then `main.css`, so the shared base styles and overrides win.
11. Add generated dx directories to `.gitignore` only if they exist. Do not add build output.
12. Update `README.md` with a short project description and the `dx serve` command. Do not turn it into marketing copy.
13. Run `cargo fmt --all`.
14. Run `cargo check` and `dx check --web`. Fix all errors and all warnings from the `portfolio` crate.
15. Run `cargo clippy --all-targets -- -D warnings` if clippy is available. If third-party macro output triggers warnings, record them and still enforce zero warnings from project code.
16. Run `dx build --web`. Confirm Tailwind regenerates `assets/tailwind.css` and the custom tokens are present. Do not hand-edit the generated file.
17. Run `git status --short` and inspect every file. Remove scratch files, screenshots, and build artifacts from the repo.
18. Do not commit.

Acceptance:

- `cargo check` and `dx check --web` exit 0 with zero project warnings.
- `cargo fmt --all -- --check` exits 0.
- `dx build --web` exits 0.
- Generated Tailwind CSS contains the custom utilities actually used by the app.
- No template leftovers, no stubs, no `TODO`, `FIXME`, `lorem`, or placeholder content.
- All copy and URLs match section 5.
- No new dependencies and no JS libraries.

### Phase 4: Verification and Defect Fixing

Owner: root (`self`).

Root runs the browser verification directly. Do not spawn a verifier worker. All implementation workers must be stopped or idle before this phase starts.

Preparation:

1. Read `PLAN.md`, `PROMPT.md`, `src/data.rs`, and the integrated source.
2. Load the `ui-e2e` skill. Load `web-perf` if available.
3. Start the app with `dx serve --web --release --port 8080 --open false --interactive false` using background process tooling. Probe `http://127.0.0.1:8080/` until it returns 200.
4. Use Chrome DevTools MCP tools or the `browser` tool, whichever is active.
5. Keep screenshots and logs in a scratch directory outside the repo, for example `$JCODE_SCRATCH_DIR`, never in the repo.
6. Stop the server when done.

Verification matrix:

| Area | Checks | Pass criteria |
| --- | --- | --- |
| Console | `list_console_messages` | Zero errors, zero warnings |
| Network | `list_network_requests` | No 404/500. Missing Google Fonts may degrade to fallbacks but must not break layout |
| Layout | Screenshots at 390x844, 768x1024, 1440x900, 2560x1440 | No horizontal scroll, no clipped cards, readable hierarchy |
| Navbar | Click every link, open and close mobile menu | Correct section scroll with fixed-header offset, menu closes, `aria-expanded` correct |
| Hero | Click and keyboard-activate all ecosystem nodes | Selected node and detail panel update, no focus loss |
| DevWP | Click and keyboard-activate all six service pills | Preview updates, no layout shift |
| Projects | Click each filter, open every project, close via X, Escape, backdrop | Correct subsets, modal scrolls, focus visible, no console errors |
| Stack | Inspect all four domains at desktop and mobile | Exact items, no overflow, no percentage bars |
| Connect | Inspect all five links | Exact URLs, handles, new-tab behavior |
| Copy | Text snapshot | Headline, subheadline, proof metrics, venture roles, footer note exact |
| Accessibility | Keyboard-only tab pass, Lighthouse audit | Visible focus, accessible names, one h1, logical headings, accessibility score >= 95 |
| Reduced motion | Emulate `prefers-reduced-motion: reduce` | No entrance animations or smooth scroll, layout intact |
| Performance | Lighthouse mobile audit on the served build | Record scores and LCP. Target performance >= 90 locally, LCP < 2.5s. Report actual values honestly |
| Source hygiene | Grep and file review | No template links, no lorem, no TODO/FIXME, no unused assets, no commit |

Report format for your own notes:

```text
Verdict: PASS | FAIL
Build served: <command and URL>
Console: <count and summaries>
Network: <failures>
Responsive: <PASS/FAIL per viewport>
Interactions: <PASS/FAIL per interaction>
Accessibility: <score and findings>
Performance: <scores, LCP, CLS, INP if available>
Defects:
- <file:line> <description> <suggested fix>
Evidence: <screenshot paths and command outputs>
```

Do not mark PASS if any required interaction or content check is unverified. Distinguish "not tested" from "passing". Fix every defect before moving to final acceptance.

### Phase 5: Final Acceptance

Owner: root (`self`).

Tasks:

1. Re-read the phase 4 results and reproduce every failure that is not already fixed.
2. Fix defects directly. If an owning worker is still available, you may assign only the affected file to that lane. Never let two workers edit the same file.
3. Rerun the affected verification checks after every fix.
4. Run the full static gate again: `cargo fmt --all -- --check`, `cargo check`, `dx check --web`, `cargo clippy --all-targets -- -D warnings`, `dx build --web`.
5. Run `dx build --web --release`. Record the final output size and any build warnings.
6. Stop all background processes. Confirm no `dx serve` remains.
7. Confirm `git status --short` contains only intended project files. Do not commit.
8. Confirm the definition of done below.
9. Report the result to the user in under five lines.

Definition of done:

- Sticky/fixed glass navbar with brand, smooth-scroll links, and GitHub CTA.
- Hero with exact headline, subheadline, CTAs, interactive ecosystem map, and proof strip.
- DevWP spotlight with value proposition, six-service interactive stack explorer, badges, and exact CTAs.
- Three venture cards with exact roles, links, and no invented URLs.
- Filterable projects grid with modal, problem/solution/highlights, and exact links.
- Four-domain stack bento with exact items and no percentage bars.
- Connect footer with five exact outbound links and the exact footer note.
- Dark obsidian, rust/amber, emerald visual system with hairline borders and responsive layouts.
- WCAG AA contrast, visible focus, keyboard operation, reduced-motion support.
- `cargo check`, `dx check --web`, and `dx build --web --release` pass with zero project warnings.
- No template leftovers, no new dependencies, no JS libraries, no commits.

---

## 8. Execution Notes (2026-12-09)

These constraints were discovered during the actual build and are now part of the repository:

- Dioxus mounts into `<div id="main">`. The page landmark uses `id="content"` to avoid a duplicate id and a broken skip-link target.
- Release wasm-opt requires `[web.wasm_opt] extra_features = ["--enable-exception-handling"]` in `Dioxus.toml` because wasm-bindgen emits exception-handling tags for JSPI wrappers.
- `public_dir = "public"` and `public/favicon.ico` prevent the initial browser request for `/favicon.ico` from 404ing before WASM injects the hashed favicon links.
- `index.html` is a lean custom shell with `lang="en"`, font preconnects, and a root favicon link. It also avoids shipping the default dx toast script.
- `--color-dim` is `#8b8b95` so metadata text meets WCAG AA on obsidian and raised surfaces.
- Section anchors use `scroll-mt-24` only. Do not add global `scroll-padding-top`, or the fixed-header offset is doubled.
- DevWP copy is synced to the DevWP repository at `v0.15.0`: single Dioxus binary, Bollard Docker Engine API, FrankenPHP, MariaDB, Redis, and Mailpit.
- 2026-12-09: Editorial redesign implemented. The page now uses a real DevWP screenshot and profile avatar, a first-person hero with a linked "Now" list, compact text sections, a notes section, and a warm serif visual system. The ecosystem map, service explorer, proof strip, stack bento, numbered eyebrows, glow, grid, glass navbar, and card-lift effects are removed. Earlier section specs in this file are historical.
- 2026-12-09: Fonts are self-hosted under `public/fonts` and preloaded from the static shell. An inline `body { margin: 0 }` reset removes the default-margin layout shift. Final Lighthouse mobile run: performance 100, accessibility 100, best practices 100, SEO 100, CLS 0.
- 2026-12-09: The "Companies" section is now "Groups". Trewhitt is presented as a grouping name for Max's own creations, not a company. Elezta remains the company and Osolo remains the consultancy.
- 2026-12-09: The "Groups" section is now "Ventures & aliases". The title names the two kinds of entry directly: Elezta and Osolo are ventures, Trewhitt is an alias. The section anchor is now `#ventures`.
