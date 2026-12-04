# LearnRust website

Landing page and documentation for the Rust Learning Lab. Astro renders both; the
docs section uses [Fumadocs](https://fumadocs.dev) through `@fumadocs/astro`.

```bash
bun install        # from the repository root (this folder is a workspace)
bun run dev        # http://localhost:4321
```

## Routes

| Route | What it is |
| --- | --- |
| `/` | Landing page: curriculum, paths, exercises, projects |
| `/docs` | Documentation, including every lesson |
| `/docs/fase/...` | One page per lesson, generated from the `.rs` files |
| `/llms.txt`, `/docs/**.md` | Plain-text and Markdown versions for agents |

## Where content comes from

- **Generated** (`bun run docs:build`): `content/docs/fase`, `latihan`, `proyek`,
  `referensi`, and `mulai/instalasi|perintah-cargo|anatomi-proyek`.
  `scripts/build-docs.mjs` reads the `//!` header of each lesson, splits its
  sections, and writes MDX with the source code and documented output attached.
- **Hand-written**: `content/docs/index.mdx`, `mulai/` guides, `jalur/`, and
  `tentang/`.

Never edit generated pages: change the Rust source or the Markdown in
`00-setup/`, `exercises/`, `projects/`, or `resources/`, then regenerate.

## Design decisions

- **Warm neutral palette, one rust accent.** Colour marks actions and state, not
  decoration. Light is the default because the site is a reading surface; a dark
  theme is available and shares its storage key with the Fumadocs provider.
- **Geist for text, JetBrains Mono for code and numbers, Instrument Serif for one
  phrase in the hero.** The mono face carries the code-first identity; the serif
  is used once, as a deliberate contrast.
- **Content first.** The hero is short, the curriculum list is dense, and there
  are no testimonial, pricing, or logo sections because the project has none.
- **Static by default, animated on top.** The landing page ships React only for
  the two CTA buttons, the GitHub tooltip, and the FAQ accordion. Everything
  else is markup: the code sample, the phase map, the terminal blocks and the
  real output are in the HTML before any script runs. Page motion is GSAP in
  plain TS modules (`src/scripts/motion/`), added as a single deferred bundle
  that runs after `astro:page-load`; React islands keep using `motion` for
  press and layout states. The two engines never share an element.
- **Motion has a job.** Every animation answers one question: what changed,
  where did it come from, did my click land. Micro 120–180ms, UI 200–300ms,
  entrances 500–700ms, nothing past 800ms. Only `transform`, `opacity` and
  `clip-path` are animated. No gradients, glass, glow, blur decoration or
  scroll hijacking; anchors keep native scrolling so `scroll-mt` and the docs
  behave the same. `prefers-reduced-motion` gets the finished state, not a
  slower version of the animation.
- **One easing.** `0.16, 1, 0.3, 1` is `EASE_OUT` in `lib/ease.ts`, `--ease-out`
  in CSS, and the GSAP `CustomEase` named `lab-out`.
- **Fonts are self-hosted with `font-display: optional`.** Geist, JetBrains
  Mono and Instrument Serif are preloaded from `public/fonts/`. `optional`
  means the face is chosen once, before first paint: a slow first load keeps
  the width-matched fallback instead of reflowing the hero a second later,
  which is what keeps CLS at 0. The full reasoning is in `MOTION-NOTES.md`.
- **Search loads on demand.** The ⌘K palette is a dynamic import plus the same
  static Fumadocs index the docs dialog uses; none of it is in the landing
  page's initial JavaScript.

## Motion map

| File | What it owns |
| --- | --- |
| `scripts/motion/index.ts` | plugin registration, `astro:page-load` init, `astro:before-swap` teardown |
| `scripts/motion/tokens.ts` | durations, the shared easing, `CustomEase` registration |
| `scripts/motion/nav.ts` | condense on scroll, magic line, scrollspy, mobile sheet, loading bar |
| `scripts/motion/hero.ts` | hero entrance, code-window typing and replay |
| `scripts/motion/reveal.ts` | `[data-reveal]`, `[data-reveal-stagger]`, `[data-split]`, `[data-rule]`, stat masks |
| `scripts/motion/rail.ts` | the four lesson steps: line scrub and active step |
| `scripts/motion/paths.ts` | phase map highlight per path |
| `scripts/motion/typed.ts` | the four validation commands typed in order |
| `scripts/motion/progress.ts` | lesson ticks from `learnrust:progress:v1` |
| `scripts/motion/theme.ts` | theme toggle, View Transition sweep, meta colour |
| `scripts/motion/copy.ts` | every copy button on the page |
| `scripts/motion/footer.ts` | footer wordmark letters |
| `scripts/palette.ts` | the ⌘K palette, loaded on first use |

Markup asks for behaviour with attributes (`data-reveal`, `data-split`,
`data-code-play`, `data-typed`), so the `.astro` files stay readable.

## beUI components

Vendored from the beUI registry (MIT) by `scripts/install-beui.py`:

- `Button` / `ButtonLink`, `BouncyAccordion`, `Tooltip`.
- `Tabs` and `AnimatedNumber` are fetched but unused: beUI's tabs reveal their
  panel after hydration, which would leave the hero code sample blank on first
  paint, and a count-up animation on real statistics makes them briefly wrong.
  Both are kept in `src/components/motion/` for future pages.

## Checks

```bash
bun run docs:build   # regenerate pages from the Rust sources
bun run check        # astro sync + tsc --noEmit
bun run build        # static build into dist/
bun run links:check  # internal links in the built site
```

`links:check` needs a build first. Regeneration is part of `bun run build`, so the
site cannot ship pages that disagree with the code.
