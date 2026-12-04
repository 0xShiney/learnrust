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
- **Static by default.** The landing page ships no React except the CTA buttons,
  the GitHub tooltip, and the FAQ accordion. The code sample is static markup so
  it is visible before any JavaScript runs.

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
