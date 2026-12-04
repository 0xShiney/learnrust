# Motion notes

What changed on the landing page, why, and what was actually verified. Written
after the work, from the code and from the browser, not from the plan.

## 1. What changed, per stage

**Foundation**

- Added `gsap` (3.15.1) and a motion layer in `src/scripts/motion/`: one bundle, initialised on `astro:page-load`, torn down on `astro:before-swap`.
- `tokens.ts` registers `CustomEase` `lab-out` = `0.16, 1, 0.3, 1`, the same curve as `EASE_OUT` and `--ease-out`.
- Pre-JS hiding is gated on `html.js` plus `prefers-reduced-motion: no-preference`; a 2.5s failsafe adds `html.motion-failed` and shows everything.
- Header markup left `Site.astro`; `Navbar.astro` and `Footer.astro` now own it.

**Navbar**

- Condenses 56px → 48px after 24px of scroll, tagline fades, bottom border strengthens.
- Magic line follows hover and focus between section links, returns to the active one; scrollspy via `IntersectionObserver` sets `aria-current`.
- 2px rust scroll-progress line `scaleX`-scrubbed on the header edge.
- Wordmark shows a blinking `_` caret on hover/focus.
- ⌘K/Ctrl K palette: dynamic import of `fumadocs-core/search/client/orama-static` on first open, results grouped by section, arrow/Enter/Esc, focus restored on close.
- Theme toggle rotates and scales its icons; the change is revealed with a View Transition circle from the button (`clip-path`), falling back to an instant switch.
- Mobile `<details>` replaced by a full-screen sheet: hamburger morphs to X, `clip-path` reveal, 30px links staggered 40ms, body locked, `inert` on main and footer, focus trap, Esc, auto-close on link/route change, header auto-hide on downward scroll.
- Icon buttons reach 44px on touch (`pointer: coarse` or ≤767px).

**Hero**

- Split-line entrance with `mask: 'lines'` and `aria: 'auto'`; the serif phrase's 1px rust underline draws after the split reverts.
- Session-scoped: the first visit in a session gets the choreography, later ones a 150ms fade (`sessionStorage`).
- Code window rebuilt on Astro's `<Code />` (Shiki) with two custom themes from the lab palette, CSS-variable driven so `html.dark` switches them. Line numbers are CSS counters, unselectable.
- Command types itself on first view, output lines fade in one by one; `Jalankan` replays it. Initial HTML already contains the full source, command and real output.
- Primary CTA reads `learnrust:progress:v1` and becomes "Lanjutkan belajar" pointing at the lesson after the last finished one.

**Sections**

- Section rules draw from the left; headings split; content rises 12px and fades, once.
- Stats: numbers rise out of a mask. No count-up — a real statistic must never be briefly wrong.
- Lesson steps: scrubbed vertical line, the step nearest the viewport centre is active, command chips copy.
- Phases: hover fill sweeps from the left, arrow slides in, title shifts 2px; one tick per real lesson, filled rust for lessons marked done (synced with the `storage` event); guide phases are italic and labelled `panduan`.
- Paths: sticky 16-segment phase map; hover/focus on a path lights its `{ from, to }` range; touch follows scroll position. Ranges are data, not parsed strings.
- Exercises: 3-dot difficulty from the real `level`, with a text label.
- Projects: stretched link, `01` → `→` on hover, `bin` chip copies `cargo run --bin <bin>` (verified against `[[bin]]` in `Cargo.toml`), `caption` and `scope="col"` added.
- FAQ: keeps `BouncyAccordion`; the chevron slot is redrawn in CSS as `+` → `×`, an open row keeps a rust left rule, and `ScrollTrigger.refresh()` runs after the layout settles.
- Repo: four validation commands typed in order; the section explicitly does not claim they were just run. "Salin 4 perintah" plus a link to the CI workflow.

**Closing CTA and footer**

- New `ClosingCta.astro`: headline, terminal block with the real `cargo run --example hello1`, copy, primary CTA (progress aware, magnetic) and GitHub; mono line with edition, minimum rustc and licence.
- Footer: four columns, external links marked ↗ with `rel="noopener"`, build strip with edition, rustc floor, example count, build date and short `git rev-parse --short HEAD` (falls back to `tanpa git`), giant clipped wordmark that is the back-to-top link with per-letter cursor lift, second theme toggle, credit row.

**Audit**

- Favicon replaced (flat `>_` mark, one colour, dark variant via `prefers-color-scheme`), `apple-touch-icon.png` and `theme-color` added.
- `Layout.astro` `lang="en"` → `id`; 404 localised as a compiler-style error in the site layout.
- Landing meta: `og:image` (new `/og/index.webp` route, same takumi pipeline), `og:url`, `og:locale`, `twitter:card`, `canonical` when `SITE_URL` is set.
- Footer used a hardcoded repo URL; now `repoUrl`. The `LICENSE-MIT` link that would 404 now points at `/docs/tentang/lisensi`.
- Search `language: 'english'` removed: the indexer defaults to a `multilingual` tokenizer, which handles Indonesian. See §4.
- Type floor raised from 11px to 12px (12.5px for functional labels).
- Astro prefetch enabled (`hover`, `prefetchAll`), `SITE_URL` wired to `site`.
- Content data moved out of `index.astro` into `lib/landing.ts` and `lib/faq.ts`.

## 2. Decisions, including what was not done

| Decision | Why |
| --- | --- |
| GSAP for page choreography, `motion` for React islands | ScrollTrigger, SplitText and scrub are what the page needs; the islands already had `motion`. One engine per element, no overlap. |
| Lesson/FAQ/paths copy moved to `lib/`, not JSON files | It is TypeScript the build can typecheck, and it is still plain content the page reads. |
| Hero headline is **not** hidden before JS | It is the LCP element. The hiding rule covers `[data-reveal]`, and the headline is excluded; the split runs after first paint on ≥768px only. On phones the headline only fades, so the paint is immediate. |
| `font-display: optional` with a width-matched fallback | Measured CLS on a phone was 0.20 with `swap`: the headline lost a line and the code window re-wrapped when Geist arrived. `optional` picks the face once, before first paint, so nothing swaps; the fallback faces carry `size-adjust` derived from measured widths (102% sans, 109% mono). |
| Code window has a fixed height | With `max-height` its height depended on how the monospace face wrapped; a fixed panel removes that source of shift. Long lines wrap inside the panel instead of being clipped. |
| Palette results are filtered client-side | The shared index also stores lesson metadata and JSX from the MDX, which is noise in a result list. Filtering in the palette keeps the docs dialog's index untouched. |
| FAQ `+`/`×` drawn in CSS | The vendored accordion owns its chevron and animates `rotate`. Overriding the transform and drawing the glyph on top gets the requested morph without forking beUI source. |
| "Lanjutkan belajar" is the swapped label; the lesson name is screen-reader text | Both labels are rendered in one grid cell, so the button's width is fixed before and after hydration. Printing `Lanjutkan: Lesson 01.02 · …` would resize the button and shift the row. |
| Magnetic limited to the two primary CTAs | Hover-only, `(hover: hover) and (pointer: fine)`, and disabled under reduced motion. |
| **Not done:** Lenis or any smooth-scroll hijack | Explicitly forbidden; native scrolling keeps `scroll-mt` and the docs consistent. |
| **Not done:** animated `width`/`height` except the header | The header condense is one element, measured at 200ms; everything else is `transform`/`opacity`/`clip-path`. |
| **Not done:** count-up on the stats | The README already rejected it: a number that is briefly wrong is worse than one that does not animate. |
| **Not done:** splitting the search index per section | The static index is ~3.7MB of JSON, fetched once on the first palette open. Splitting it is an indexer change in the docs, not a landing-page change; noted in §4. |

## 3. Verification

Commands, all run from the repository root:

| Command | Result |
| --- | --- |
| `bun run check` (`docs:build`, `astro sync`, `tsc --noEmit`) | pass |
| `bun run build` | pass — 160 pages |
| `bun run links:check` | pass — 160 pages, no broken internal links |

Browser: Playwright against the running dev server (Chromium), light and dark.

| Check | Result |
| --- | --- |
| Horizontal overflow at 320, 375, 768, 1280, 1536 | 0 at all five widths |
| CLS (PerformanceObserver, fresh load) | **0** at 320, 375, 768, 1280, 1536 |
| LCP (same runs, dev server, no CPU/throttle) | 428–676ms |
| Long tasks > 50ms during init | 0 observed |
| Navbar condense | 56px → 48px after scroll, border strengthens |
| Magic line / scrollspy | line moves on hover with width and x; `aria-current` follows `#jalur` |
| Mobile sheet | opens with `clip-path` at 0%, body locked, `main` inert, focus inside, Esc closes and restores focus to the toggle |
| Touch targets at 390 | menu 44×44, theme 44×44, GitHub 44×44 |
| Palette | `ownership` → 60 results, grouped, `Esc` closes, `inert` removed |
| Theme toggle | class + `localStorage.theme` + `theme-color` stay in sync; no flash between landing and docs |
| Copy buttons | `data-copied="true"` and the live region says "Kode tersalin" |
| `ClientRouter` landing → docs → landing | no console errors, no duplicate nav listeners (`data-nav-bound="1"`), theme preserved, hero not re-run in the same session |
| `prefers-reduced-motion: reduce` | every reveal/heading/rule visible (0 hidden of 57), caret and loading bar disabled, no overflow |
| JavaScript disabled | content is in the HTML: 14 sections, 19 highlighted code lines, real output, FAQ rows, all 100 lesson ticks, both CTAs |

Bundle size, landing page, gzip:

| | Before | After |
| --- | --- | --- |
| Initial JS (scripts + island chunks, import graph) | 18.5 KB | 66.9 KB |
| Difference | — | **+48.4 KB** |
| ⌘K palette (lazy, first open only) | — | +63 KB (`orama-static` + parser) |

Initial JavaScript grew by 48.4 KB, inside the 70 KB budget. The palette is not
part of that: it is a dynamic import plus the same 3.7 MB static index the docs
dialog uses, fetched when the reader asks for search.

**What was not verified**

- **Lighthouse was not run.** This VM has no Chrome or Lighthouse, and the
  browser available to me is remote, so it cannot be pointed at a local
  Lighthouse run. The Performance/Accessibility/SEO scores in the brief are
  therefore unmeasured; CLS, LCP and long tasks above come from
  `PerformanceObserver` in a real Chromium, which is a different and narrower
  measurement than a Lighthouse audit.
- LCP figures are from an unthrottled dev server, not a throttled mobile run.
- The route-change loading bar exists and is wired to
  `astro:before-preparation`, but its 1-frame animation was not captured.
- Real hardware touch was not tested; `pointer: coarse` behaviour is inferred
  from the CSS contract plus the ≤767px fallback I added.
- No screen-reader pass; keyboard paths (sheet, palette, accordion, copy) were
  exercised, reading order was not.

## 4. Findings that need the repository owner

- **Licence files are missing.** `Cargo.toml` says `MIT OR Apache-2.0` and the
  docs page describes it, but there is no `LICENSE-MIT` / `LICENSE-APACHE` in
  the repo root. The footer now links to `/docs/tentang/lisensi` instead of a
  404; the files still need to be added by the owner. I did not invent their
  contents.
- **Search language.** There is no Orama `indonesian` tokenizer to switch to:
  the indexer now defaults to a `multilingual` tokenizer, so the fix was to
  remove `language: 'english'` rather than replace it. Results for Indonesian
  queries are better, but no stemming exists for Indonesian in this stack.
- **Search index size.** `/api/search` is 3.7 MB of JSON. It is lazy on the
  landing page but that is a large download on a phone; splitting the index by
  section is an indexer-level decision.
- **`@fontsource*` packages are now unused** in CSS because the faces are
  self-hosted from `public/fonts/`. They can be removed from `package.json`
  once nothing else imports them.
- The `beUI` `Tabs` and `AnimatedNumber` components are still vendored but
  unused, for the same reasons as before.
