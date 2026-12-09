> **Redesign note (2026-12-09):** The site was rebuilt as an editorial page.
> The current content and structure live in `src/data.rs` and `README.md`.
> The original brief below is retained as historical context.
> Trewhitt is a grouping name for Max's creations, not a company.
> This English site is the Trewhitt site at `trewhitt.au` (canonical) and
> `max.trewhitt.au`. The Swedish version belongs at `trewhitt.se` and
> `max.trewhitt.se`.

You are an expert Rust and Dioxus web developer and UI/UX designer. Build a complete, visually striking, high-performance personal brand and venture showcase website for **Max Trewhitt (`SpiZeak`)** inside this fresh Dioxus project.

### Goal & Positioning
This is **not** a job-seeker resume—it is an authoritative **Founder & Principal Engineer Hub** built to establish recognition and market Max's work across three pillars:
1. **Personal Engineering Brand (`SpiZeak`):** Systems & Full-Stack Engineer bridging native Rust tooling and resilient web platforms.
2. **Flagship Open-Source Product (`DevWP`):** Marketed like a high-converting developer product launch.
3. **Organizations & Ventures (`Elezta`, `Trewhitt`, `Osolo`):** Clear visibility into the commercial SaaS venture, independent studio, and senior consultancy work Max builds and leads.

### 1. Tech Stack & Architecture
- **Framework:** Dioxus (use idiomatic RSX, `#[component]` macros, reactive state via `use_signal`, and smooth section navigation or `#[derive(Routable)]`).
- **Styling:** Tailwind CSS (verify `Dioxus.toml` and `assets/` first so Tailwind or scoped CSS compiles and hot-reloads cleanly with `dx serve`).
- **Assets & Icons:** Use crisp inline SVGs (or `lucide-dioxus`) and the `asset!("/assets/...")` macro for local assets.
- **Target:** Web (WASM), fast initial load, zero unnecessary JS dependencies.

### 2. Visual Direction & Aesthetic
- **Theme:** **"Systems Minimalism & Architectural Precision"** — a dark-first obsidian palette (`#0A0B0E` background, `#12141A` elevated cards, subtle `1px` hairline borders) accented with warm Rust-orange/amber (`#F97316` / `#FB923C`) and crisp terminal emerald (`#10B981`) status indicators.
- **Design Ethos:** Anchored by Terry A. Davis's line: *"An idiot admires complexity, a genius admires simplicity."* Clean spacing, sharp visual hierarchy, zero visual clutter.
- **Typography:** Pair a geometric display font (`Space Grotesk` or `Plus Jakarta Sans`) with a clean sans (`Inter`) and a ligature-ready monospace font (`JetBrains Mono` or `Monaspace Neon`) for tags, architecture labels, and metadata.
- **Polish:** Subtle GPU-accelerated hover transitions, WCAG AA+ contrast, and responsive layouts from mobile to ultrawide desktop.

### 3. Page Sections & Components (`src/components/`)

1. **Sticky Glassmorphic Navbar (`Navbar`):**
   - Brand mark (`Max Trewhitt` / `@SpiZeak`), smooth-scroll links (`DevWP`, `Ventures`, `Projects`, `Stack`, `Connect`), and a prominent `GitHub` CTA button (`https://github.com/SpiZeak`).

2. **Hero & Proof Bar (`Hero`):**
   - **Headline:** *"Building lean software—from native Rust developer tools to commercial SaaS."*
   - **Subheadline:** Systems & Full-Stack Engineer. Co-founder of Elezta, creator of DevWP, and architect behind mission-critical web platforms.
   - **CTAs:** Primary button (`Explore DevWP`) and secondary button (`Ventures & Work`).
   - **Interactive Visual:** A pure-Dioxus/SVG interactive **"Ecosystem Map"** connecting Max's core domains (`Native Rust & Linux`, `Commercial SaaS`, `Enterprise Web`) with clickable nodes that highlight key shipped work.
   - **Proof Strip:** Compact credibility metrics bar (`34 DevWP Releases`, `Upstream rust-analyzer Contributor`, `8+ Years Production Architecture`, `600+ Multisite Scale`).

3. **Flagship Product Showcase — DevWP (`DevWpSpotlight`):**
   - Styled as an open-source product landing section with high visual weight.
   - **Value Proposition:** Position **DevWP** (`https://github.com/SpiZeak/DevWP`) as the fast, native desktop alternative to bloated local WordPress environments—a **single Rust binary built with Dioxus** that drives the Docker Engine API and runs **FrankenPHP, MariaDB, Redis, and Mailpit**.
   - **Interactive Stack Explorer:** Clickable service pills (`Dioxus + Rust Core`, `Docker Engine API`, `FrankenPHP`, `MariaDB`, `Redis`, `Mailpit`) that dynamically update a preview panel explaining how DevWP orchestrates each layer cleanly.
   - **Product Badges & CTAs:** `v0.15.0` • `MIT License` • `Pure Rust + Dioxus` • `Cross-Platform Desktop` • `CLI + GUI`, paired with `"Star on GitHub"` (`https://github.com/SpiZeak/DevWP`) and `"Download Latest Release"` (`https://github.com/SpiZeak/DevWP/releases`) buttons.

4. **Organizations & Ventures (`VenturesSection`):**
   - A 3-column showcase dedicated to the organizations and commercial initiatives Max builds and operates:
     1. **Elezta — Co-Founder & Lead Engineer:** Commercial B2B SaaS platform built for electrical contractors—streamlining quoting, work orders, supplier catalogs, and Swish/Stripe invoicing. Include distinct links for the marketing site (`https://elezta.se`) and the SaaS application (`https://app.elezta.se`).
     2. **Trewhitt (`https://trewhitt.au`) — A grouping name for Max's creations:** English site at `trewhitt.au` and `max.trewhitt.au`; Swedish site at `trewhitt.se` and `max.trewhitt.se`.
     3. **Osolo — Senior Web Developer & Consultant:** 8+ years architecting and scaling high-traffic digital platforms, membership organizations, and large WordPress/WooCommerce ecosystems.

5. **Selected Open Source & Engineering Work (`ProjectsGrid` + `ProjectModal`):**
   - Filterable by category using `use_signal`: `All`, `Rust & Systems`, `Web & Tooling`, `Open Source`.
   - **Cards:**
     - **DevWP** — Native desktop local WordPress manager (`Rust`, `Dioxus`, `FrankenPHP`, `Docker`).
     - **Upstream Rust (`rust-lang/rust-analyzer`)** — Merged pull requests improving developer tooling in the official Rust language server.
     - **Embedded Rust & Hardware Systems** — Bare-metal firmware (`Embassy`, `Ariel OS`) targeting Nordic `nRF54L15` & `nRF52840` microcontrollers.
     - **Enterprise WordPress & Multisite Tooling** — Large-scale Bedrock/Sage architectures, 600+ site multisite networks, and open-source utilities (`press-wind-helpers`, `avif-express`, `zola-tailwind`).
   - Clicking any card opens `ProjectModal` with architecture highlights, problem-to-solution breakdown, and direct links.

6. **Technical Capabilities Bento (`StackBento`):**
   - 4 structured domain cards (no arbitrary skill percentage bars):
     - **Systems & Native:** `Rust`, `Tauri`, `Dioxus`, `Embassy`, `Probe-rs`
     - **Product & Frontend:** `TypeScript`, `React`, `Vite`, `Next.js`, `Bun`, `Tailwind CSS`
     - **Platform & Backend:** `PHP 8.x`, `Roots Bedrock & Sage`, `WooCommerce`, `MySQL / MariaDB`, `Redis`
     - **Infrastructure & Linux:** `EndeavourOS`, `Docker`, `Nginx`, `Ubuntu Server`, `Cloudflare`, `GitLab CI`

7. **Connect & Footer (`Footer`):**
   - Clear outbound cards/links for collaboration, open-source discussion, or venture inquiries:
     - GitHub: `https://github.com/SpiZeak`
     - Website: `https://trewhitt.au` (English; Swedish at `https://trewhitt.se`)
     - Elezta (Marketing): `https://elezta.se`
     - Elezta (SaaS App): `https://app.elezta.se`
     - DevWP: `https://github.com/SpiZeak/DevWP`
   - Footer note: *"Max Trewhitt (SpiZeak) • Built in Rust & Dioxus."*

### 4. Execution Rules
1. Inspect `Cargo.toml` and `Dioxus.toml` first to verify the exact installed Dioxus version and asset APIs so there are zero deprecated syntax errors.
2. Put all copy, venture profiles, DevWP stack specs, and project data in strongly typed structs inside `src/data.rs` so content updates are trivial.
3. Ensure `cargo check` / `dx check` passes with zero errors or warnings before finishing.
