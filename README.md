# Declart

[![CI](https://github.com/iyulab/declart/actions/workflows/ci.yml/badge.svg)](https://github.com/iyulab/declart/actions/workflows/ci.yml)
[![npm](https://img.shields.io/npm/v/@iyulab/declart)](https://www.npmjs.com/package/@iyulab/declart)
[![Crates.io](https://img.shields.io/crates/v/declart-core)](https://crates.io/crates/declart-core)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)

<p align="center">
  <img src="assets/hero.png" alt="A Declart declaration — kind, view, title and four labeled items in TOML — rendered as a four-step cycle diagram" width="100%">
</p>

> Prose diagrams for written content. Declare what to show — the engine decides how it looks.

Declart is a **prose diagram** library: diagrams that belong in blog posts, reports, documentation, and slide decks — not in codebases. You describe the structure in a few lines of TOML or JSON. The engine handles layout, typography, spacing, and styling. No colors, coordinates, or fonts in the source.

**[📖 Documentation & Spec](https://iyulab.github.io/declart/)** · **[🛝 Live Playground](https://iyulab.github.io/declart/playground/index.html)** — edit a declaration and watch it render in your browser · **[🔌 Obsidian plugin](https://github.com/iyulab/obsidian-declart)** — render `declart` code blocks in your notes

## Twelve diagram kinds

<img src="assets/gallery.png" alt="Gallery of the twelve diagram kinds: flow, tier, hierarchy, timeline, matrix, hub_spoke, venn, comparison, state, system, stack and fields, each rendered from a short declaration" width="100%">

Every diagram above is rendered from a declaration of a few lines; the sources are in [`assets/src/`](assets/src/). See [Scope](#scope) for what each kind covers.

## Install

```bash
cargo install --git https://github.com/iyulab/declart
```

Or build locally:

```bash
git clone https://github.com/iyulab/declart
cd declart
cargo build --release
# binary at target/release/declart
```

## Usage

Create a declaration file:

```toml
# maslow.toml
kind = "tier"
title = "Maslow's Hierarchy of Needs"

[[items]]
label = "Self-actualization"

[[items]]
label = "Esteem"

[[items]]
label = "Love & Belonging"

[[items]]
label = "Safety"

[[items]]
label = "Physiological"
```

Render to SVG:

```bash
declart render maslow.toml
# writes maslow.svg
```

Validate without rendering:

```bash
declart validate maslow.toml
```

`--strict` additionally fails when a label would be cut short with "…" (`declart render --strict` fails the same way and writes nothing):

```bash
declart validate --strict maslow.toml
```

Export to PNG:

```bash
declart render maslow.toml --format png
# writes maslow.png — text is drawn with the fonts installed on this machine
```

Watch and auto-rebuild on changes:

```bash
declart watch maslow.toml
# watches maslow.toml, rewrites maslow.svg on every save
# use --format png for PNG output
```

Pipe to stdout:

```bash
declart render maslow.toml --stdout > diagram.svg
```

## Why Declart

**Mermaid for engineers. Declart for writers.**

If you need technical diagrams — ERD, sequence, class diagrams, full state machines with guards, actions, or nested states — use Mermaid. It handles those better.

Declart solves a different problem: the diagram you sketch on a whiteboard to explain an idea in a blog post, report, or slide deck. The kind that should take seconds to write and look consistent without any design decisions.

Today, that kind of diagram is stuck in two places:

- **PowerPoint SmartArt** — binary files, unreachable by Git, automation, and LLM workflows
- **Design tools (Canva, Figma)** — require design skill, break reproducibility

Declart makes prose diagrams reproducible, version-controlled, and LLM-generatable. We deliberately stop where comprehension stops: no arbitrary graphs, no pixel control, and a cap on how much one diagram holds. Complexity that exceeds a reader's comprehension is out of scope by design.

## Principles

These are anchors. Every future design decision must be consistent with them.

1. **Data, not pixels.** Declarations contain only data and the kind of diagram. No colors, coordinates, dimensions, fonts, or visual styles in source files.
2. **Semantic over visual.** Meaning belongs in the source (`status: critical`, `emphasis: primary`). Visual mapping belongs in the engine.
3. **Beauty is the engine's responsibility.** Users should never need design skill to produce a publishable diagram.
4. **LLM-first.** The declaration format must be the simplest possible thing a language model can generate correctly and a human can review at a glance.
5. **One representation per diagram.** Each `kind + view` pair has exactly one valid schema. No aliases, structural variants, or flags that change interpretation. Two declarations expressing the same diagram are byte-for-byte identical except for whitespace.

> **This README is the design anchor.** All future implementation decisions must remain consistent with the principles, scope, and non-goals stated here. Changes to this document require deliberate revision, not drift.

## Kind and View

Declart organizes declarations on two axes.

**Kind** is the *data contract*. It defines which fields exist, what they mean, and how they are structured. Two declarations belong to the same kind if and only if their schemas are structurally identical — same fields, same types, same constraints.

**View** is the *semantic intent*. It declares how the engine should interpret and render the data within its kind. View is optional: when omitted, the engine selects the most appropriate rendering automatically.

```toml
kind = "flow"     # data contract: items that pass through stages
view = "cycle"    # intent: interpret this flow as a repeating loop

[[items]]
label = "Plan"
```

`view = "cycle"` is a semantic declaration, not a visual instruction. It means "this flow is intended to be understood as a closed loop." The engine decides what that looks like. View values occupy the same space as `emphasis = "primary"`: they express *meaning*, not *appearance*.

### Naming principle

> **Kind names describe the relationship between items — not their visual form.**

The test: *"What is the relationship between these items?"* If the answer changes, the kind changes. If only the visual changes, the view changes.

| Kind | Relationship | Decision question |
|------|-------------|-------------------|
| `flow` | Sequential stages | Do items pass through stages? |
| `tier` | Ordered levels | Are items ranked layers (pyramid) or nested rings (onion)? |
| `hierarchy` | Parent-child tree | Do items have explicit parent references? |
| `timeline` | Temporal position | Do items come before and after one another in time (milestones, periods, stages)? |
| `matrix` | Two-axis position | Are items placed in a 2×2 grid? |
| `hub_spoke` | Radial connection | Do items radiate from a center? |
| `venn` | Set intersection | Are items overlapping groups, or three of which only two go together? |
| `comparison` | Criteria evaluation | Is it a table — items against criteria, options or points in time? |
| `state` | Named lifecycle | Do items move between named states? |
| `system` | Bounded components and links | Are components grouped in boundaries or linked beyond a tree? |
| `stack` | Corresponding layers | Are layered structures set side by side? |
| `fields` | Division of a whole | Is one thing divided, in order, into parts with lengths? |

### Decision rule

> **New kind** when the data structure is genuinely different from all existing kinds and cannot be expressed as a view of one.
> **New view** when the data has the shape of an existing kind and the rendering intent differs. A view may have one field of its own.

This is the boundary that prevents kind proliferation. Layout variants, visual alternatives, and semantic reframings of the same data are always new views, never new kinds.

### Criteria: adding a new kind

1. The data structure is structurally distinct from all existing kinds.
2. The difference cannot be bridged by a view of an existing kind.
3. Multiple concrete use cases justify the new schema.

### Criteria: adding a new view

1. The view name expresses semantic intent, not visual description (`"cycle"`, not `"circular"`).
2. The data has the shape the kind already describes. A view may add one field of its own (`actor` in `swimlane`, `answer` in `decision`); one that needs more is a different structure.
3. The engine produces a meaningfully distinct rendering.

---

## Scope

### Diagram kinds (in scope)

Anchored on the categories PowerPoint SmartArt established, prioritizing what existing diagram-as-code tools leave uncovered.

- **Flow** (`kind = "flow"`) — process steps, PDCA loops, conversion funnels, swimlanes; views: `process`, `cycle`, `funnel`, `swimlane`
- **Tier** (`kind = "tier"`) — ranked levels, priority pyramids, nested onion layers; views: `pyramid`, `concentric`
- **Hierarchy** (`kind = "hierarchy"`) — org charts, fishbone cause-and-effect, mind maps, decision trees; views: `org_chart`, `fishbone`, `mind_map`, `decision`
- **Matrix** (`kind = "matrix"`) — 2×2 grids with two axes; optional item classification into quadrants (BCG growth-share, Gartner Magic Quadrant)
- **Hub-and-Spoke** (`kind = "hub_spoke"`) — radial connections from a center
- **Venn** (`kind = "venn"`) — overlapping set intersections, choose-two-of-three trade-offs; views: `overlap`, `tradeoff`
- **Timeline** (`kind = "timeline"`) — milestones and periods, by date or in order only (qualitative roadmaps, generations); views: `calendar`, `ordinal`
- **Comparison** (`kind = "comparison"`) — item × criteria evaluation table
- **State** (`kind = "state"`) — system lifecycle as named states and directed transitions
- **System** (`kind = "system"`) — a conceptual architecture: components in nested boundaries, joined by labelled links (at most 16 nodes, 6 groups and 24 links)
- **Stack** (`kind = "stack"`) — two or three layered structures side by side, with the layers that correspond
- **Fields** (`kind = "fields"`) — one thing divided into parts in order: packet headers, instruction formats, addresses

Roadmaps are covered by `timeline` periods (`start` + `end`); precise Gantt scheduling (dependencies, progress, resources) stays out of scope.

### Output

- **SVG is the primary output.** Vector-first, embeddable in documents, web, presentations, and PDFs.
- **Every SVG is one accessible image**: `role="img"` on the root, the declaration's `title` (or the kind name) as `<title>`, and a text equivalent of the content in declaration order as `<desc>` — read by screen readers when the SVG is inlined. The same text comes from `describe()` for an `<img alt>`. The text is written in the declaration's `lang` (`en`, the default, or `ko`): a Korean diagram sets `lang = "ko"` and gets `프로세스: 가 → 나.` instead of `Process: …`, with `lang` on the SVG root too.
- Other formats (PNG, PDF rasterization) are downstream concerns, not part of the core engine.

### Distribution

- **CLI** — `declart-cli` binary
- **Rust library** — `declart-core` crate (parse + render API)
- **WebAssembly** — `declart-wasm` (wasm-pack, browser + Node.js)
- **C ABI** — `declart-ffi` (shared library + `declart.h` header, for P/Invoke and ctypes callers)
- **Node.js** — `@iyulab/declart` npm package (WASM wrapper, CommonJS + ESM, Node.js 16+)
- **Browser/Bundler** — `@iyulab/declart-web` npm package (WASM wrapper, ESM, Vite · webpack · Rollup)

## Non-goals

Explicit boundaries that protect focus:

- **Not for engineering diagrams.** Flowcharts, sequence diagrams, ER diagrams, executable state machines (guards, entry/exit actions, nested or parallel states) — use Mermaid, D2, or PlantUML. Declart is for prose, not code. The `state` kind is a small named lifecycle for explaining a system in a document: labeled states, optional triggers, and nothing a runtime would need.
- **Not a free-form drawing tool.** No arbitrary node-edge graphs. Declart renders declared structure, not drawn shapes. `state` transitions and `system` links only connect items you declared, the engine chooses the layout, and a `system` diagram is capped at 16 nodes, 6 groups and 24 links — a diagram that needs more is two diagrams. `system` is a conceptual architecture for prose, not a deployment, network or runtime specification.
- **No pixel-level control.** No positions, no per-element colors, no font overrides in source.
- **Not interactive.** Declart produces static visuals. Animation and interactivity are out of scope.
- **No WYSIWYG editing.** Declart is source-first. Visual editors are not part of the project.
- **No PowerPoint round-trip.** Declart outputs embeddable SVG but does not read or write `.pptx` files.

## What's included

- **12 diagram kinds** — `flow`, `tier`, `hierarchy`, `timeline`, `matrix`, `hub_spoke`, `venn`, `comparison`, `state`, `system`, `stack`, `fields` — with a semantic **view** layer on top.
- **Semantic item attributes** — `emphasis` (importance) and `status` (`success`/`normal`/`warning`/`critical` health signal), declared as meaning, not styling. The `status` marker is dual-encoded by **color and shape** (circle/triangle/diamond) so it reads in monochrome and for colorblind readers.
- **Theming** — 5 built-in themes (`default`, `monochrome`, `accessible`, `warm`, `dark`) plus user-defined TOML themes, and a transparent backdrop for diagrams that sit directly on the page (`--transparent`, `{ transparent: true }`). No visual styling in source files.
- **TOML and JSON input** — write declarations in either; the engine auto-detects the format.
- **Multiple distributions** — CLI binary, Rust crate, WebAssembly, C ABI, and npm packages `@iyulab/declart` (Node.js) and `@iyulab/declart-web` (browser/bundler) (see [Distribution](#distribution)).
- **Prebuilt binaries** — GitHub Releases for Linux (musl), macOS, and Windows.
- **Interactive playground** — [live WASM editor](https://iyulab.github.io/declart/playground/index.html) with URL permalinks and zoom/pan.
- **Spec site** — language-independent grammar specification, published at [iyulab.github.io/declart](https://iyulab.github.io/declart/).
- **LLM guide** — prompt templates for generating every kind, so a model can produce valid declarations on the first try.
- **Editor & docs tooling** — VS Code extension (live preview, diagnostics, Markdown code blocks), an [Obsidian plugin](https://github.com/iyulab/obsidian-declart), and an `mdbook-declart` preprocessor for inline SVG in mdBook.

See [CHANGELOG.md](CHANGELOG.md) for version history.

## Browser / Vite

For Vite, webpack, or Rollup apps, use `@iyulab/declart-web` instead of `@iyulab/declart`.

```bash
npm install @iyulab/declart-web
```

Install `vite-plugin-wasm` so Vite handles `.wasm` imports automatically:

```bash
npm install -D vite-plugin-wasm
```

```ts
// vite.config.ts
import wasm from 'vite-plugin-wasm';
export default { plugins: [wasm()] };
```

```tsx
import { render } from '@iyulab/declart-web';

const svg = render(`
kind = "flow"
[[items]]
label = "Plan"
`, 'default');
```

On a dark page, render with the `dark` theme and a transparent backdrop so the diagram sits on the page's own color:

```ts
const svg = render(source, dark ? 'dark' : 'default', undefined, { transparent: true });
```

Showing the SVG through `<img>` hides its `<title>`/`<desc>` from assistive technology — give the image the same text as `alt`:

```ts
import { render, describe } from '@iyulab/declart-web';

img.src = `data:image/svg+xml,${encodeURIComponent(render(source))}`;
img.alt = describe(source); // e.g. "Process: Plan → Do → Check."
```

> **Note:** `@iyulab/declart` is Node.js-only (`require('fs')` in the WASM glue). For browser environments always use `@iyulab/declart-web`.

## License

MIT

---

Built by [iyulab](https://github.com/iyulab).