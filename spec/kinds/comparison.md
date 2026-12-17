# Comparison Table Kind — Specification

## Purpose

Presents items (rows) against criteria, options or points in time (columns), as a table of text. Each row lists its cells in the order of the columns.

## TOML Schema

```
kind = "comparison"
title = <string>?         # optional diagram title

[[columns]]
label = <string>          # criterion, option or point in time (required)
emphasis = "primary" | "secondary"   # optional

[[rows]]
label = <string>          # item being compared (required)
cells = [<string>, ...]   # one text per column, in column order; "" = empty cell (required)
emphasis = "primary" | "secondary"   # optional
```

### Constraints

| Constraint | Rule |
|-----------|------|
| Rows | 1–20 |
| Columns | 1–16 |
| `cells` | Exactly as many as there are columns. A missing cell is an error, not an empty one: the cells after it would all be one column off |

A cell is text. Merged cells, totals and the format of a single cell are a spreadsheet's job.

## Rendering Specification

- **Canvas**: drawn close around the table, so it grows with the columns and rows
- **Columns**: each as wide as its longest text, from 72px up to 220px — wider when there are few columns. A longer text wraps onto up to three lines, then shrinks, and is cut with `…` only when it still does not fit
- **Rows**: each as tall as its text
- **Header row and row labels**: apex-tinted; cells alternate between two row backgrounds
- **Emphasis**: a `primary` column or row is ringed and its cells are bold; a `secondary` one has a paler header

## Example

```declart
kind = "comparison"
title = "JavaScript Framework Comparison"

[[columns]]
label = "Performance"

[[columns]]
label = "Ecosystem"

[[rows]]
label = "React"
cells = ["★★★★", "★★★★★"]

[[rows]]
label = "Vue"
cells = ["★★★★", "★★★"]
```

## Example Files

- `valid/basic.toml` — 2 rows × 2 columns
- `valid/no_title.toml` — title omitted
- `valid/empty_cells.toml` — every cell empty
- `valid/dense_over_time.toml` — ten points in time, with a primary row and column
- `valid/basic.json` — JSON format
- `invalid/no_rows.toml` — missing rows → error
- `invalid/no_columns.toml` — missing columns → error
- `invalid/cells_named_by_column.toml` — cells as keys named by column, the shape before `cells` → error that says how to change it
- `invalid/too_few_cells.toml` — fewer cells than columns → error
- `invalid/too_many_columns.toml`, `invalid/too_many_rows.toml` — over the limit → error

<!-- limits:start — generated; do not edit by hand -->
## Label capacity

How long a label can be before the engine sets it smaller, wraps it, or cuts it short with "…". Each number is measured by rendering a small reference declaration with a growing label and reading the diagnostics `render_detailed` returns, so the table always agrees with them. Lengths are in characters written without spaces: Hangul syllables are one em wide, Latin lowercase letters about half that. **unchanged** is the longest label shown at the usual size on one line; **whole** is the longest shown without "…". A slot's width depends on its siblings, so read a number as a guide for the reference declaration named in the second column and use `declart validate --strict` for the declaration itself.

A dash means the engine reports nothing for the slot up to 120 characters: the slot holds more than that, or the picture grows with the label and a very long one gives a very wide picture.

| Slot | Measured in | Hangul (unchanged / whole) | Latin (unchanged / whole) |
|------|-------------|----------------------------|---------------------------|
| `columns[].label` | 2 columns, 2 rows | 63 / 87 | 117 / — |
| `rows[].label` | 2 columns, 2 rows | 33 / 48 | 64 / 90 |
| `rows[].cells[]` | 2 columns, 2 rows | 69 / 96 | — / — |
| `title` | 2 columns, 2 rows | 50 / 64 | 95 / — |

<!-- limits:end -->

<!-- schema:start — generated; do not edit by hand -->
## Schema

What a declaration of this kind may contain, as `declart schema` and `schema()` report it. The value lists and counts are the ones the parser checks, and a test holds every field, count and rule to the parser in both directions, so a declaration written to this page parses. The prose above is the explanation; this is the reference.

**Fields**

| Field | Type | Required | Values / meaning |
|-------|------|----------|------------------|
| `kind` | enum | yes | `comparison` |
| `title` | string | no |  |
| `lang` | enum | no | `en`, `ko` — language of the text equivalent (`<title>`, `<desc>`) and the SVG root's `lang`; a regional tag such as `ko-KR` is accepted, English when omitted |

**`columns`** — 1 to 16 elements

| Field | Type | Required | Values / meaning |
|-------|------|----------|------------------|
| `label` | string | yes |  |
| `emphasis` | enum | no | `primary`, `secondary` |

**`rows`** — 1 to 20 elements

| Field | Type | Required | Values / meaning |
|-------|------|----------|------------------|
| `label` | string | yes |  |
| `cells` | string[] | yes | one text per column, in the order of the columns; `""` is an empty cell |
| `emphasis` | enum | no | `primary`, `secondary` |

**Rules**

- every row has exactly as many `cells` as there are columns

<!-- schema:end -->
