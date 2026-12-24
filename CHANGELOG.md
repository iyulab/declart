# Changelog

## Unreleased

### Added

- **`label_split`: a word broken across lines is reported.** A word too wide for its slot even at the smallest size is broken between two characters; that was not reported at all, or as `label_shrunk`. `render_detailed` now returns `label_split` for it (`renderDetailed` in the npm package), and `limits` counts such a label as changed — the **unchanged** numbers of the label-capacity tables now are what they say, the longest label on one line. `validate --strict` still fails for missing text only. **Breaking (Rust API)**: `DiagnosticCode` gains `LabelSplit`.

### Changed

- The documentation site and its playground are deployed when a version is published, not on every change, so they show the version `npm install` gives.

### Fixed

- **`label_shrunk` is reported only when the written size is smaller.** A label a hair too wide was reported and then drawn at the usual `font-size`, since sizes are written with one decimal.
- **A word stays in one piece wherever the smallest size allows it.** A word more than 15% too wide was broken between two characters at full size (`ChildProcessGuar` / `d` in an org chart). It is now set smaller first, down to the kind's smallest label size.
- **Lines that carry meaning reach 3:1 against the background in every built-in theme** (WCAG 2.2 SC 1.4.11): the dashed line of an `exception` transition in `state` (1.4:1 before), the connectors of a `mind_map`, the branches of a `decision` tree, the twigs of a `fishbone`, and the guides and leaders of a `timeline`. A custom theme gets the same: a line too faint on its background moves towards the theme's `apex` color.

## v0.27.0

Two new kinds (`stack`, `fields`), three new views (`hierarchy` decision, `venn` tradeoff, `timeline` ordinal), and a text equivalent in the diagram's own language (`lang`). A `comparison` row now lists its cells in column order — existing declarations need rewriting.

### Added

- **`lang` — the text equivalent in the diagram's language**: `describe()`, the SVG `<title>` of an untitled diagram and the SVG `<desc>` were always English (`Comparison of 행 by A. 행: A 값.`), which reads wrongly as alternative text for a Korean diagram. Every kind takes an optional `lang` (`en`, the default, or `ko`; a regional tag such as `ko-KR` is accepted): the engine then writes the text equivalent in that language and sets `lang` on the SVG root, so a screen reader switches voice for the diagram. Only the engine's own phrasing changes — the diagram's labels and `title` are never translated, and the Korean sentences avoid particles that depend on the label's last sound. Any other language is an error (`lang = "ja"` fails with the list of supported ones) rather than English under a page marked otherwise. A declaration without `lang` renders exactly as before. `describe` and `render` read it from the declaration — they take no new argument. `schema` lists the field. **Breaking (Rust API)**: every diagram struct gains `lang`, and there is a new enum `Lang`.
- **New kind `stack`: two or three layered structures side by side.** `[[stacks]]` names them and `[[layers]]` lists the layers of each from top to bottom. A layer's `covers` names the layers of the first stack it corresponds to, and the engine draws it level with them and as tall (OSI and TCP/IP, one service in place of three). Without `covers` the layers are equal and stand on one floor, so a layer one side lacks shows as an empty place. `schema`, `limits`, `describe` and `declart init stack` cover it. **Breaking (Rust API)**: `Diagram` gains `Stack`.
- **New kind `fields`: one thing divided without gaps into parts, in order** — a packet header, an instruction format, an address, a code word. `[[fields]]` lists the parts with their `length`; `word` is the length of a row, and the widths follow exactly. A field longer than a row fills whole rows as one box; the last field may have no length (options, data). A row that does not add up is an error that says which row and by how much. Without `word` the fields stand in one row, and without `length` only the order is shown. `schema` reports the new type `integer` for `length` and `word`. **Breaking (Rust API)**: `Diagram` gains `Fields` and `FieldType` gains `Integer`.
- **`hierarchy` takes `view = "decision"`: questions, and where each answer leads** — classification criteria, "which one should I use" guides. Every node but the first question has an `answer`, written on the branch that leads to it; a node with nothing below it is a conclusion and is drawn with round ends. A question has two or more answers, all different, and a diagram at most 20 nodes. Labels may repeat in this view, and an error points at a node by the answers that lead to it. **Breaking (Rust API)**: `HierarchyView` gains `Decision` and `HierarchyNode` gains `answer`.
- **`venn` takes `view = "tradeoff"`: three qualities of which only two go together** (CAP; scope, time and cost). The sets are the corners of a triangle and an intersection is the text on the side between its two sets; a side may have none. It takes exactly three sets, and an intersection of all three is an error. Without `view`, or with `view = "overlap"`, the picture is the same as before. **Breaking (Rust API)**: `VennDiagram` gains `view: VennView`.
- **`timeline` takes `view = "ordinal"`, for an order without calendar dates** — generations, stages, eras. A `date` is the name of a place in the order, the order is the one the events are declared in, and a period's `start` and `end` name two of those dates. Dates stand at equal distances; overlapping periods stack in rows as before. Without `view`, or with `view = "calendar"`, nothing changes. `views("timeline")` now lists both. **Breaking (Rust API)**: `TimelineDiagram` gains `view: TimelineView`.

### Changed

- **Breaking: a `comparison` row lists its cells in `cells`, in the order of the columns.** A row had one key per column, named by the column's label, so renaming a column meant editing every row, and a name with a space or in Korean had to be quoted. Write one text per column and `""` for an empty cell: `Cost = "Low"` / `"Lead time" = "3 weeks"` becomes `cells = ["Low", "3 weeks"]`. An old declaration is an error that names the columns in order; a row with too few or too many cells is an error too. A column may now be labelled `label`. **Rust API**: `ComparisonDiagram` holds `ComparisonColumn` and `ComparisonRow { label, emphasis, cells }`; `ComparisonCell` is gone.
- **A `comparison` grows with its content**: a column is as wide as its longest text and a row as tall as it needs, on a canvas drawn close around the table, instead of equal columns on 800px. It takes 16 columns and 20 rows (8 and 10 before), and columns and rows take `emphasis`.

### Fixed

- **Every label set smaller is reported (`label_shrunk`).** A `funnel` stage, a `concentric` or `pyramid` layer, a `matrix` axis, quadrant header or item and a `timeline` period were set smaller without a diagnostic, so `render_diagnosed` / `renderDetailed` returned nothing for a label drawn at 10px. Where shrinking is enough, the label is now always shown whole: rounding could cut one with "…" that fitted after the shrink. `limits` follows.
- **`declart render -o picture.png` writes a PNG.** Without `--format` it wrote SVG under the `.png` name. `render` and `watch` now take the format from the extension of `--output`, and SVG when there is none or it is neither. `--format svg -o picture.png`, or the reverse, is an error.
- **Labels are set at one size across the kinds, and wrap before they shrink or are cut.** `hub_spoke`, `cycle`, `mind_map`, `fishbone`, `timeline` milestones and `comparison` cells kept a label on one line, so a label of a few words was set at 10px and cut with "…" in a box with room for two lines. They now wrap like the other kinds, at the theme's label size (a fishbone's contributing causes and the cells of a `comparison` were smaller). `matrix` axis ends and `timeline` dates are 12px instead of 9 and 10. A word slightly too wide for its box is set a little smaller instead of being split between two lines, in every kind that wraps.
- **A fishbone's contributing causes no longer overlap each other.** Three under one cause were drawn over one another, and with many causes the boxes were too. Each now has its own line; branches are as long and as far apart as their labels need, and the canvas follows. The labels also take the theme's text color, so they can be read on a dark page.
- **`timeline` labels and dates do not run into each other.** Milestones close together had their labels and dates drawn over one another. A label now takes the free side of the axis, or a higher row on a leader line; dates stack in rows below the axis.
- **The canvas is drawn close around the picture** for `hub_spoke`, `cycle`, `mind_map`, `org_chart`, `fishbone` and `timeline`. A mind map or a three-part cycle was more than half empty, and a small org chart stood left of its title; a `swimlane` without a title had no margin above its header. The size of these pictures changes; a page that shows them at their own size shows every kind's labels at the same size.
- **A label a little too long for its box wraps at full size instead of standing smaller beside the others.** It was set on one line down to 85% of the label size, 12px beside 14px, even where two lines fitted. One that needs no less than 92% still stays on one line; below that it wraps, and shrinks only when wrapping does not fit or would split a word.
- **A `venn` intersection that names no region of the picture is an error.** One whose `sets` held an unknown label was left out or drawn in another region, and two of the same sets were drawn over each other; both passed validation. An intersection now names two or more different sets by label, each combination at most once, and set labels are unique.
- **The text alternative of a `hierarchy` keeps every node.** A node that named its parent by label was left out of `describe` when the parent also had an `id`.
- **A `hierarchy` node that cannot be drawn is an error.** The `fishbone` view left out every node below the second level, and nodes whose parents form a ring were piled on one spot; both passed validation, `--strict` included. The message says which node and what to change.
- **`mind_map` boxes no longer overlap when there are many branches** — the rings move apart until they do not.
- **`system` links and their labels no longer run through the title.**
- **Korean and Japanese text is drawn in a sans-serif font.** The SVG named only Noto Sans, which has no Hangul or kana, so the viewer picked any font that has them, and `--format png` often ended in a serif. A picture with Hangul or kana now names the fonts of that script too (Noto Sans KR / JP, Noto Sans CJK, Apple SD Gothic Neo, Hiragino Sans, Malgun Gothic, Yu Gothic, Meiryo), and PNG export follows the list. Ideographs alone do not say which language they are in, so that choice is still the viewer's. `font-family` is now written once, on the root `<svg>`, instead of on every `<text>`.

## v0.26.1

The npm packages ship the licence texts they name. The renderer is unchanged.

### Fixed

- **The npm packages carry their licence texts.** `@iyulab/declart`, `@iyulab/declart-web`, `rehype-declart` and `remark-declart` said MIT in `package.json` but shipped no `LICENSE`, so an application that bundles them had no text to put in its notices. Each now contains `LICENSE`; the two that carry the compiled renderer also contain `THIRD-PARTY-NOTICES.md` and `OFL.txt` for the crates and the font in it.

## v0.26.0

Titles and names that stay inside the picture: a long `title` and a long `swimlane` actor are fitted and reported when cut, and a `tier` leader line no longer touches its label. `declart validate --strict` now fails on a title or an actor that had to be cut.

### Fixed

- **A long title stays inside the picture.** Every kind drew its `title` on one line whatever its length, so on a narrow diagram a title of about forty letters ran past both edges and was clipped, with no diagnostic. A title wider than the canvas is now set a little smaller, then on two lines, and is cut with "…" only when that is still too long (`label_truncated`; `declart validate --strict` fails on it). `limits` gives a capacity for `title` in every kind. Titles that fitted are drawn as before.
- **A `swimlane` actor's name stays inside its lane.** A long name ran over the next lane; it now wraps and shrinks, is reported when cut, and `limits` gives a capacity for `items[].actor`.
- **A tier layer's leader line stops short of the label it points to.** The line ended exactly where the outside label's first glyph began, so it touched the letter; it now leaves a small gap, and the canvas that grows for such a label grows by the same amount.

## v0.25.0

Labels that fit: lines break at a separator before a word is split, a fishbone draws its title, `matrix` axis ends are named by the declaration, and `tier`, `state` and `venn` labels sit and fit where a reader expects them.

- **Lines break at a separator before a word is split**: a label such as `보정계수·단가 적용` or `input/output stage` may now break after a middle dot, a slash or a comma, so the words on either side stay whole. A comma or slash between digits (`1,250,000`) never breaks.
- **A fishbone diagram draws its `title`** when `effect` is given — the title was dropped. Without `effect` the title still labels the end of the spine, once.
- **The npm packages carry a README** (`@iyulab/declart`, `@iyulab/declart-web`).
- **`matrix` axis ends are named by the declaration, and a long quadrant label wraps**: `x_low`, `x_high`, `y_low` and `y_high` (all optional) name the two ends of each axis. The engine used to draw an English "Low" and "High" at the ends of both axes whatever the declaration said, which could not be switched off or translated and said something false about a matrix whose axes have no order (a confusion matrix). An end that is not named is now not labelled, so a declaration that relied on the engine's "Low" / "High" names them; a name longer than a sixth of its axis is cut with "…" and reported as `label_truncated`. A quadrant label without items that was too long for its cell used to be shrunk past the cell edge; it now wraps onto up to three lines, then shrinks, and is cut with "…" only when it still does not fit, so `limits` now gives a capacity for `quadrants[].label`. **Breaking (Rust API)**: `MatrixDiagram` gains `x_low`, `x_high`, `y_low` and `y_high`.
- **A `tier` pyramid layer's `status` marker sits beside its label**: the marker was drawn on the layer's slanted right edge, so it hung over the edge in every layer and over the label in a narrow one. It is now drawn just before the label inside the layer (after it when the label is set outside on a leader line), and the label makes room for it, so a layer that carries a marker may set its label a little smaller or put it outside sooner. Layers without a `status` are unchanged.
- **A `state` transition drawn as a straight line keeps its trigger next to it**: the trigger label was raised as far above the row as an arc's label, so with several transitions it was no longer clear which line it belonged to. When it fits between the two circles it now sits just above its own line (the gap between the circles grows a little to hold it); a longer trigger is still raised over the circles. Arcs are unchanged.
- **`venn` set and intersection labels are fitted, and reported when they do not fit**: a set's name and an overlap's label were drawn on one line whatever their length, past the circle and the canvas edge, with no diagnostic. They now wrap onto up to three lines, shrink, and are cut with "…" only when still too long (`label_truncated`; `declart validate --strict` fails on it), and `limits` gives a capacity for `sets[].label` and `intersections[].label`. A two-set diagram's set name is set in the crescent between the circles' centres, so a long name takes more lines there than before; short labels are drawn as before.

## v0.24.0

A schema and a label-capacity table a pipeline can read before it writes a declaration, a strict mode on the CLI, timeline emphasis and status, a three-set `venn` that lays out its regions, and a bound on the cost of a very long label.

- **`timeline` events take `emphasis` and `status`**: the shared optional fields that `flow`, `tier`, `hub_spoke` and `matrix` already had. A `primary` milestone gets a larger marker and a bold label, a `primary` period a bold label and an outline; `secondary` draws the marker or bar in a lighter tint. A `status` of `success`, `warning` or `critical` draws the usual color-and-shape marker — beside a milestone's label, and in the right end of a period bar (just right of a bar too narrow to hold its label). Declarations that use neither field render exactly as before.
- **`venn` with three sets lays out its regions**: the three circles overlapped so much that the regions covered by only two of them all but vanished, and every intersection label was drawn near the middle on top of the others (`APIs`, `Infra`, `CI/CD` and `Full-Stack` ran together). The circles now sit with each one's edge through the other two's centers, a set's name is drawn in the part only that circle covers, a two-set intersection label in the part only those two cover, and the three-way label in the middle. Two-set diagrams are unchanged.
- **A very long label no longer costs seconds**: fitting a label into its box was more than linear in the label's length — a 15,000-character label took about five seconds to render in every kind. Only the first 300 characters of a label are looked at now; a longer one is cut there with "…" and reported as `label_truncated`, as a label that does not fit its box already was. Rendering time no longer depends on the label's length. Labels of up to 300 characters render exactly as before.
- **Schema — `schema(kind, view)`** (new, Rust `declart_core::schema`, `Schema`, `Field`, `Collection`, `FieldType`; wasm `schema`; Node `schema`; CLI `declart schema <kind> [--view]`): what a declaration of a kind may contain — the fields with their types, whether they are required and the values an enum field takes, how many elements each collection holds (`items` of a `funnel` 2 to 10, `quadrants` exactly 4, ...), and, in words, the rules that do not fit a field (one root for an `org_chart`, `date` or `start` and `end` for a timeline event, ...). `kinds()` named the kinds and nothing else, so a caller learned a field or a limit by failing a parse. The lists and numbers are the constants the parser itself checks (the error hints are built from them too), and a test holds the schema to the parser in both directions: every field and value it lists is accepted, every required field is required, every count and rule is enforced, and every field the parser reads is listed. A kind without a given view is read as its default view (`flow` as `process`, `tier` as `pyramid`); a `hierarchy` has none because the roots decide. Every `spec/kinds/*.md` now holds its generated schema; a test fails when a page no longer matches.
- **Label capacity — `limits(kind, view)`** (new, Rust `declart_core::limits`, `SlotLimit`, `Capacity`; wasm `limits`; Node `limits`; CLI `declart limits <kind> [--view]`): how many characters a label can have in each place it goes before the engine sets it smaller or wraps it (`unchanged`) and before it cuts it short with "…" (`whole`), for Hangul and for Latin text. The numbers are measured, not tabulated: each is found by growing a label in a small reference declaration until `render_diagnosed` reports the change, so a limit and a `label_truncated` diagnostic always agree. The reference declaration is named in each row because a slot's width depends on its siblings. A dash (`null`) means the engine reports nothing for that slot up to 120 characters, which is not a promise that any length fits — `matrix` quadrants, `venn` sets and intersections and `state` transition triggers are not fitted at all. Every `spec/kinds/*.md` now ends with its generated capacity table; a test fails when a table no longer matches what the engine measures.
- **`--strict` on the CLI** (new, `declart validate --strict` and `declart render --strict`): fails with a non-zero exit code when a label would be cut short with "…", the same rule as `validate(input, { strict: true })` in the Node package — a label only set smaller is not an error. The message names each label and what to change; `render --strict` writes no file when it fails.

## v0.23.0

The `system` kind — conceptual architecture diagrams with nested boundaries and labelled links — plus label diagnostics and a `state` that fits its labels.

- **`system` kind** (new): a conceptual architecture diagram — components in nested boundaries, joined by labelled links. `[[groups]]` (with an optional `parent`, two deep at most), `[[nodes]]` (`group`, `role` = `store` / `external` / `actor`, plus `emphasis` and `status`) and `[[links]]` (`from` / `to` naming a node or a whole group, `label`, `direction` = `forward` / `both` / `none`, `relation` = `direct` / `indirect`). Coordinates, sizes and routes are never declared: the engine lays each group out first and treats it as one box, so boxes never overlap; links run along horizontal and vertical lines around the components, not through them, and every label is set whole (a group label is held to one line and a link label to about 180 px; `render_diagnosed` reports a label that had to be shrunk or cut). Diagrams drawn near the limits take well under 100 ms in a release build. A diagram holds at most 16 nodes, 6 groups and 24 links — more is a validation error that says to split it. `declart init system`, the playground, the spec page and the LLM guide cover it; the README's non-goals now say where `system` stops.
- **Breaking (Rust API)**: `Diagram` gains a `System` variant, so an exhaustive `match` on it needs a new arm. TOML/JSON declarations are unaffected, and `KINDS` now lists `system`.

- **Diagnostics — what the engine changed to make labels fit** (new, Rust `declart_core::render_diagnosed`, `Diagnostic`, `DiagnosticCode`; wasm `render_detailed`, Node `renderDetailed`): a label too wide for its slot was cut short with "…" or set smaller, and `render` returned a normal SVG either way, so a pipeline that never looks at the picture could not tell a faithful rendering from one that dropped text. `render_diagnosed` returns the SVG together with a list of diagnostics — `label_truncated` (text is missing from the picture) and `label_shrunk` (set smaller, nothing missing) — each with the label as declared, a message and a hint. An empty list means every label is in the picture as declared. The SVG is identical to the one `render` gives. `validate(input, { strict: true })` (Node) also fails when a label would be cut short with "…" — a label only set smaller is not an error.
- **`state` fits its labels and separates its transitions**: a state circle was a fixed size, so a label of more than a few characters was cut short (`느린 시작` became `느린 시…`, and English words such as `Completed` were broken or cut), and every transition was a straight line on the row of states, so opposite transitions drew over each other, a transition between non-adjacent states passed through the states in between, and trigger labels were set on top of one another. A state circle now grows until its whole label fits (wrapped at spaces, never breaking a word) and only a label too long for the largest circle is shrunk or cut short, as `label_shrunk` / `label_truncated` report. Transitions are arcs above (forward) and below (backward) the row; arcs whose labels or paths would collide take separate lanes, and a lone transition between two adjacent states stays a straight line. Declarations are unchanged.

## v0.22.0

Diagrams that read in any language and sit on any page — wide-character measurement, wrapped labels, an accessible SVG, a transparent backdrop and a dark theme.

- **Label text always meets WCAG AA contrast**: a label's color was picked by a brightness threshold, so on mid-tone fills in a gradient it could fall below 4.5:1 (white on `#5A7A9B` in the default theme was 4.48:1). The text color is now whichever of the theme's `on_dark` / `on_light` contrasts more with the fill, and plain white or black when neither reaches 4.5:1. Every built-in theme's gradient meets AA at every step; labels on mid-tone fills may turn black or white where they were navy or white.
- **Transparent backdrop** (new): `--transparent` (CLI), `{ transparent: true }` (the fourth argument of `render`, `renderJson` and `renderWithThemeToml` in `@iyulab/declart` and `@iyulab/declart-web`), `Theme::without_backdrop()` (Rust) leave the full-size background rectangle out, so the page's own color shows through. The theme's background color still sets what emphasis rings, matrix axes and table stripes are derived from.
- **`dark` built-in theme** (new): a dark slate surface with a light-blue to deep-blue gradient and light text, for dark pages — usually with the transparent backdrop. Every built-in theme now also lists `dark` (`themes()`, CLI `--theme`, playground).
- **SVG output is an accessible image** (new): the root carries `role="img"`, its first children are `<title>` (the declared `title`, or the kind and view such as `Process diagram`) and `<desc>` (a text equivalent of the content in declaration order — `Process: Upload → Parse → Index.`, `Hierarchy: CEO (CTO (Platform), CFO).`, the quadrants and their items for `matrix`, rows and cells for `comparison`, states and transitions for `state`). Screen readers announce an inlined diagram by that name and description instead of as an empty graphic. No `id` references are used, so several diagrams on one page cannot collide.
- **`describe()`** (new, Rust `declart_core::describe` / `accessible_name`, `@iyulab/declart` and `@iyulab/declart-web`): returns the same text equivalent for a declaration — use it as `alt` when the SVG is shown through `<img>`, where its `<desc>` is not read.
- **Box labels wrap instead of shrinking far** (`flow` `process` and `swimlane` views, `hierarchy` `org_chart`): a label that would need more than a slight shrink (below 85% of the label size) to stay on one line is set on up to three lines, shrinks toward the minimum size only when the box cannot hold the wrapped lines, and is truncated with `…` only when it still overflows at that size — so a long label is shown whole where it used to be cut. Lines break at spaces, and between characters in Chinese and Japanese text written without spaces. Labels that fit on one line, or need only that slight shrink, render exactly as before.
- **`comparison` renders the same SVG on every run**: cell values were emitted in hash-map order, so the same declaration could produce differently ordered output from one run to the next. Cells now follow row order, then declared column order.
- **Hangul, CJK and other wide characters are measured at their drawn width**: the bundled font has no glyph for them, so they were measured with the font's `.notdef` advance — narrower than the one-em width the viewer's fallback font draws. A long Korean label was therefore neither shrunk nor truncated enough and spilled out of its box over the neighbouring arrow. East Asian wide and fullwidth characters (UAX #11 `W`/`F`) without a glyph now count as one em, so shrink-to-fit and truncation keep them inside the box in every kind. Latin, Greek and Cyrillic labels measure exactly as before.

## v0.21.0

Timeline periods — qualitative roadmaps with milestones and phases on one time axis.

- **`timeline` events can be periods** (new): an event declares either `date` (a milestone, unchanged) or `start` + `end` (a period). Periods render as bars below the axis with the label inside (or beside a short bar) and the date range underneath; overlapping periods stack into separate rows, non-overlapping ones share a row. The axis spans through the latest period end.
- **Inclusive period ends**: a partial `end` covers its whole year/month — `start = "2024-02"`, `end = "2024-03"` runs through March 31. `end` before `start` is a validation error.
- **Stricter dates**: timeline dates must be real calendar dates — `2024-13` and `2024-02-30` are now rejected (they were previously accepted and mispositioned).
- **Breaking (Rust API)**: `TimelineEvent.date: String` is replaced by `TimelineEvent.when: TimelineWhen` (`Point(date)` / `Span { start, end }`). TOML/JSON declarations using `date` are unaffected, and point-only timelines render byte-identically.
- **Every kind listed everywhere**: `declart_core::KINDS` is the single list of kinds; the CLI `init` hint, the unknown-kind error, and the WASM/Node `kinds()` now include `state` (previously omitted). `declart init state` is new, and `declart init comparison` now prints a valid declaration.
- **README**: the `state` kind's boundary against engineering state machines is stated explicitly, and the CLI usage examples name the files the CLI actually writes.
- **Docs & playground**: `spec/kinds/timeline.md` (fields, inclusive dates, rendering), `spec/kinds/state.md` (scope), the LLM guide, the README decision table (now with `state`), and the playground timeline example cover the changes.

## v0.20.0

`concentric` view for `tier` — nested rings (onion model) for containment and dependency.

- **`tier` gains `view = "concentric"`** (new): renders the ordered item list as nested concentric rings instead of a pyramid. Item order reads inner → outer — the first item is the innermost core, each subsequent item a ring enclosing it. Expresses containment / outer-depends-on-inner relationships (architecture layers, stakeholder rings, product layers).
- **Same data structure as `pyramid`**: no new kind, no new schema. `concentric` is a rendering intent over the identical ordered-item model. `emphasis` (primary ring outline / secondary tint) and `status` (corner markers) work exactly as in `pyramid`.
- **Rendering**: core = apex color (dark), periphery = base color (light); labels stacked in the upper hemisphere, shrunk-to-fit and truncated when a band is too tight (no leader lines, which would cross rings).
- **Docs & playground**: `spec/kinds/tier.md`, the LLM guide, `docs/src/introduction.md`, `README.md`, and a new `Tier (concentric)` playground example all cover the view.
- **Tests**: concentric renderer + tier dispatch + parse coverage added; spec-suite gains a concentric valid example. All core unit + spec-suite pass; clippy clean.

## v0.19.0

Common `status` semantic attribute — qualitative "traffic-light" health signal for reports.

- **`status` item field** (new): `success` / `normal` / `warning` / `critical`. Orthogonal to `emphasis` — an item can be both `primary` and `critical`. Supported on `flow` (process/cycle/funnel/swimlane), `tier`, `hub_spoke`, and `matrix` (quadrants). Declaring it on other kinds is a parse error.
- **Dual-encoded marker**: rendered as a small corner marker encoded by **both color and shape** (success=circle, warning=triangle, critical=diamond) so it stays readable in monochrome and under color-vision deficiency. `normal` and omitted `status` render no marker. The marker is visually independent of `emphasis`.
- **Theme status palettes**: all four built-in themes define a status palette; `accessible` uses colorblind-safe Okabe-Ito colors. Custom TOML themes accept an optional `[status]` section (falls back to the default palette).
- **Docs & playground**: `spec/schema.md`, `spec/kinds/{flow,tier,hub_spoke,matrix}.md`, the LLM guide, and a new playground example all cover `status`.
- **Matrix item placement** (new): `matrix` gains an optional `[[items]]` array to classify items into quadrants (BCG growth-share, Gartner Magic Quadrant). Each item declares `quadrant` by position (`top-left`/`top-right`/`bottom-left`/`bottom-right`) and may carry `emphasis`/`status`. Assignment is by category, never coordinates. Max 6 items per quadrant. Label-only matrices are unchanged (backward compatible); when a quadrant has items its label renders as a header.
- **Code quality**: resolved the remaining `too_many_arguments` clippy warning in `mind_map.rs`.
- **Tests**: 177 core unit + 20 spec-suite pass; clippy clean.

## v0.17.1

Documentation and code quality improvements:

- **`hierarchy` spec docs**: Added `id` and `effect` fields to field tables in `spec/kinds/hierarchy.md` and `docs/src/kinds/hierarchy.md`. Added org_chart-with-id example. Updated fishbone view description to reference `effect` field (with `title` fallback).
- **LLM guide**: Updated fishbone, org chart, and Tips table to reflect `effect` field and `id`-based `parent` references.
- **Playground**: Fishbone example now includes `effect = "High Latency"`.
- **Code quality**: Resolved 6 clippy warnings in `declart-core` (dead code, range check, sort_by_key, self_convention).

## v0.17.0

Design integrity release — naming correctness, id-based references, fishbone effect field, CLI warnings.

- **`sequence` → `flow`** (breaking): `kind = "sequence"` renamed to `kind = "flow"`. Using `kind = "sequence"` now produces a migration hint: `` `sequence` was renamed to `flow` in v0.17 ``.
- **`tier` kind** (new): `kind = "tier"` + `view = "pyramid"` for ranked/layered diagrams. Previously `sequence + view = "pyramid"` — now semantically correct. Using `kind = "flow" + view = "pyramid"` gives a migration hint.
- **Hierarchy `id` field**: `HierarchyNode` gains optional `id: Option<String>`. Set `id = "cto"` to allow `parent = "cto"` references that survive label renames. Backward compatible — label-based parent still works.
- **Fishbone `effect` field**: `HierarchyDiagram` gains `effect: Option<String>`. When set, used as the spine-end label instead of `title`. Separates chart title from the effect being analyzed.
- **Hierarchy auto-select CLI warning**: `declart render`/`declart validate` emits `warning: hierarchy view auto-selected: org_chart (1 root node)` + hint when `view` is omitted. Rendering proceeds normally.
- **Kind taxonomy** (8 kinds): `flow`, `tier`, `hierarchy`, `timeline`, `matrix`, `hub_spoke`, `venn`, `comparison`.
- **Tests**: 167 pass.

## v0.16.0

kind+view 2단계 아키텍처 — 11 kinds → 7 kinds + view layer.

- **kind+view architecture**: `kind` (data contract) + `view` (semantic declaration) 2-layer design. Kind determines field structure; view declares meaning, engine decides visuals.
- **11 → 7 kinds**: `sequence` absorbs process/cycle/funnel/pyramid views; `hierarchy` absorbs org_chart/fishbone views. Remaining 5 kinds unchanged.
- **`view` field**: optional semantic declaration. Omit to let the engine auto-select (sequence → `process`; hierarchy → `org_chart` when root=1, `fishbone` when root≥2).
- **`declart init <kind>`**: updated templates use new kind names.
- **Spec suite**: rewritten for new kind+view structure (152 tests).
- **Downstream crates**: declart-wasm, declart-ffi, mdbook-declart, declart-cli — all updated.
- **Spec docs**: sequence.md + hierarchy.md added; old kind-specific docs removed.

## v0.15.1

Patch: fishbone sub-item overlap fix + npm publish CI improvements.

- **Fishbone sub-item layout**: sub-item labels no longer overlap cause boxes. Sub-branches now attach to the lower 50% of the cause branch and extend horizontally; labels are positioned above/below the sub-branch line rather than in the cause box area.
- **npm publish CI**: fixed `--out-dir` absolute path for wasm-pack, added skip-if-already-published guard for all three packages.

## v0.15.0

Markdown ecosystem plugins — remark/rehype integration for Astro, Next.js, Docusaurus, MDX, VitePress.

- **`remark-declart`** (`packages/remark-declart`): remark plugin for Markdown pipelines
  - Transforms ` ```declart ` code blocks to inline SVG figures at build time
  - Options: `theme`, `width`, `themeToml`
  - Error-resilient: invalid declarations emit `<figure class="declart-error">` instead of crashing the build
  - Works with Astro, Next.js MDX, Docusaurus, VitePress, and any remark-based pipeline
- **`rehype-declart`** (`packages/rehype-declart`): rehype plugin for HTML AST pipelines
  - Transforms `<pre><code class="language-declart">` blocks to inline SVG figures
  - Uses `hast-util-from-html` for proper hast integration (no `rehype-raw` required)
  - Same options as `remark-declart`
- **npm publish CI** (`.github/workflows/publish-npm.yml`): publishes `@iyulab/declart`, `remark-declart`, `rehype-declart` on tag push
- **Spec pages**: all 11 diagram kind pages now use ` ```declart ` examples — rendered as live SVG via `mdbook-declart` in the spec site
- **151 tests** (unchanged — remark/rehype tests use node:test, separate from Cargo workspace)

## v0.14.0

VS Code Extension + mdbook-declart preprocessor — editor integration and Markdown ecosystem support.

- **VS Code Extension** (`packages/vscode-declart`): new extension for VS Code 1.90+
  - Side-by-side SVG preview: click ⊞ in editor title bar (or **Declart: Open Preview to the Side**)
  - Preview follows the active Declart file automatically
  - Live re-render as you type (no save required)
  - Theme toolbar: default / monochrome / accessible / warm
  - Inline diagnostics: parse errors underlined in editor with line/column info
  - Markdown integration: ` ```declart ` code blocks render as inline SVG in VS Code Markdown Preview
  - Install via `.vsix` (GitHub Releases); Marketplace coming after first user confirmation
- **mdbook-declart** (`crates/mdbook-declart`): mdBook preprocessor that renders ` ```declart ` code blocks to inline SVG at build time. No JS required at read time.
  - Spec site (`docs/`) integrated: `[preprocessor.declart]` in `book.toml`
  - `docs/build.ps1` + `docs/build.sh` + `spec-site.yml` CI updated
- **151 tests** (+5 mdbook-declart unit tests)

## v0.13.0

Input simplification — three breaking changes that reduce declaration verbosity.

- **Timeline partial dates**: `date` now accepts `YYYY`, `YYYY-MM`, or `YYYY-MM-DD`. Partial forms are treated as the first day of that year/month. Existing `YYYY-MM-DD` files are unchanged.
- **Org Chart label-as-id**: `id` field removed from `[[nodes]]`. `label` is now the unique node identifier; `parent` references the parent node's `label` directly. All existing `id = "..."` fields must be removed.
- **Comparison row-inline cells**: `[[cells]]` array removed. Cell values are now declared inline within each `[[rows]]` entry, keyed by column label (e.g., `Performance = "★★★★"`). `[[columns]]` is still required for column ordering. Column label must not be `"label"`.
- **146 tests**

## v0.12.0

Ecosystem expansion: distribution automation, JSON input, ESM npm package, Comparison table kind.

- **GitHub Releases** (`release.yml`): cross-platform binaries for Linux musl, macOS (x86_64 + arm64), Windows — tag a `v*` release to trigger
- **install.sh / install.ps1**: one-line install scripts for each platform
- **cargo-binstall**: `[package.metadata.binstall]` manifest for `cargo binstall declart`
- **JSON input** (`parse_json`, `parse_auto`): accepts JSON equivalents of all TOML declarations; CLI and WASM auto-detect format
- **WASM `render_json()`**: explicit JSON rendering entry point
- **`@iyulab/declart` ESM**: `exports.import` → `index.mjs`; `renderJson`, `renderWithThemeToml` exposed
- **Comparison table kind** (`kind = "comparison"`): rows × columns grid with optional cell values; 1–10 rows, 1–8 columns
- **Spec JSON examples**: `valid/basic.json` for all 11 kinds
- **141 tests**

## v0.11.0

Visualization quality hardening (Phase 11-A/B) + LLM-friendly documentation.

- **Fishbone**: causes > 20 → validation error; ≤8 causes recommended in spec
- **Funnel**: items > 10 → validation error
- **Timeline**: label available width now scales with event density (was hardcoded 100px)
- **Matrix**: x/y axis labels scale down and truncate on overflow
- **LLM guide**: `docs/src/llm-guide.md` — 10 kinds × prompt templates, validate workflow, tips
- **Spec suite**: invalid examples for fishbone/funnel density limits added
- **Docs**: `introduction.md` now lists all 10 kinds; SUMMARY.md links to LLM guide

## v0.10.0

User-defined TOML themes + rendering quality pass.

- **`Theme::from_toml()`**: declare custom themes in TOML (`[colors]` + optional `[typography]`)
- **CLI `--theme file.toml`**: load a custom theme file at render time
- **WASM `render_with_theme_toml()`**: browser rendering with custom theme string
- **Playground**: Custom theme TOML editor panel
- **`truncate_text()`**: integrated into all 10 renderers (cycle, timeline, fishbone, hub_spoke)
- **`is_dark()` threshold**: 140 → 128 (WCAG AA)
- **Org Chart centering**: asymmetric subtree centering fix
- **spec/themes/**: valid (corporate, minimal) + invalid (missing_apex, bad_hex, short_hex) suite

## v0.9.0

Two new diagram kinds + four themes + rendering improvements.

- **Org Chart kind**: hierarchical tree, flat TOML with `parent` references, elbow connectors
- **Funnel kind**: tapered trapezoid stages, marketing/sales pipelines
- **accessible theme**: Okabe-Ito Blue palette, color-blind safe
- **warm theme**: terracotta gradient for consulting decks
- **`truncate_text()` helper**: ellipsis for over-width labels (Process, Funnel)
- **Hub-Spoke**: min 2 spokes validation
- **Phase 8-C research**: theme system design + expressiveness levers documented

## v0.8.0

Renderer quality improvements + Playground UX.

- **Fishbone**: fish head arrowhead + 45° diagonal sub-item branches
- **Matrix**: `position` field for explicit quadrant mapping (top-left/right, bottom-left/right)
- **Timeline**: dynamic canvas width (n × 55px minimum spacing)
- **label_size_min**: 10px minimum (WCAG accessibility)
- **Playground URL permalink**: base64 `?d=` parameter for sharing
- **Playground Header/Footer**: branding, GitHub, Docs, license links
- **Playground Preview zoom/pan**: wheel zoom, drag pan, fit-to-view

## v0.7.0

Playground v2 + rendering bug fixes.

- **Hub-Spoke / Cycle**: connector rectangle clipping (no gap between arrow and node)
- **Pyramid apex label**: leader line for narrow apex layers; dynamic canvas expansion
- **Matrix**: Low/High axis direction indicators
- **Playground**: draft auto-save (localStorage), SVG export button, error line numbers, drag resize

## v0.6.0 / v0.6.1

PNG export + watch mode + rendering fixes.

- **PNG export**: `declart render --format png` via `resvg`
- **Watch mode**: `declart watch diagram.toml` — auto-rebuild on save
- **Hub-Spoke / Cycle connector fix**: `rect_clip()` for accurate edge start/end points

## v0.5.0 / v0.5.1

Spec site + WASM + bindings + Playground.

- **Spec site**: mdBook skeleton, GitHub Actions CI (`spec-site.yml`)
- **`declart-wasm`**: wasm-pack WASM bindings (render, validate, kinds, themes)
- **`declart-ffi`**: C ABI shared library + `declart.h` header
- **`@iyulab/declart`**: Node.js npm package (CommonJS + TypeScript types)
- **Interactive Playground**: all 8 original kinds, live WASM rendering, theme toggle

## v0.4.0

Rendering polish + DX.

- **Emphasis rendering**: `emphasis: primary/secondary` for all 8 kinds
- **`declart init <kind>`**: scaffold starter TOML for any kind
- **Monochrome theme**: second built-in theme; `--theme` CLI flag
- **`--width` flag**: viewBox-preserving proportional scale
- **Improved error locations**: TOML parse errors surface line/column numbers

## v0.3.0

Four relationship diagram kinds.

- Hub-and-Spoke, Venn, Timeline, Fishbone / Ishikawa

## v0.2.0

Three process/structural kinds.

- Process (sequential steps), Cycle (closed loop), Matrix 2×2

## v0.1.0

Foundation.

- Pyramid renderer, TOML parse pipeline, spec suite infrastructure, default theme
