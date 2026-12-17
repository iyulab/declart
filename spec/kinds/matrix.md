# Matrix 2×2

A two-by-two matrix diagram. Used for prioritization, strategy frameworks, and categorization with two independent axes.

## Fields

| Field      | Required | Type           | Description                                      |
|------------|----------|----------------|--------------------------------------------------|
| kind       | yes      | `"matrix"`     | Must be exactly `"matrix"`                       |
| title      | no       | string         | Title rendered above the diagram                 |
| x_axis     | yes      | string         | Label for the horizontal axis                    |
| y_axis     | yes      | string         | Label for the vertical axis                      |
| x_low      | no       | string         | Name of the left end of the horizontal axis (e.g. `"Low effort"`) |
| x_high     | no       | string         | Name of the right end of the horizontal axis     |
| y_low      | no       | string         | Name of the bottom end of the vertical axis      |
| y_high     | no       | string         | Name of the top end of the vertical axis         |
| quadrants  | yes      | array of 4     | Exactly 4 quadrants, in reading order            |
| items      | no       | array of Item  | Optional items classified into quadrants (BCG/Gartner style) |

## Quadrant fields

| Field    | Required | Type   | Description                                                             |
|----------|----------|--------|-------------------------------------------------------------------------|
| label    | yes      | string | Text displayed in the quadrant                                          |
| emphasis | no       | string | `"primary"` or `"secondary"`. See schema.                               |
| status   | no       | string | `"success"`, `"normal"`, `"warning"`, or `"critical"`. See schema.      |
| position | no       | string | Explicit cell: `"top-left"`, `"top-right"`, `"bottom-left"`, `"bottom-right"` |

## Quadrant order

**Without `position`** (default): Quadrants are declared in reading order (left-to-right, top-to-bottom):
1. Top-left (high Y, low X)
2. Top-right (high Y, high X)
3. Bottom-left (low Y, low X)
4. Bottom-right (low Y, high X)

**With `position`**: All four quadrants must each declare a distinct `position`. Order in the file does not matter.
When any quadrant has `position`, all four must specify it.

## Item placement (optional)

Beyond naming the four quadrants, you can classify items into them — the BCG growth-share matrix
(Stars / Cash Cows / Question Marks / Dogs) and Gartner Magic Quadrant pattern. Items are an
**optional** `[[items]]` array; omit it for a label-only matrix (backward compatible).

| Field      | Required | Type   | Description                                                  |
|------------|----------|--------|--------------------------------------------------------------|
| label      | yes      | string | Text displayed for the item                                  |
| quadrant   | yes      | string | Owning quadrant by position: `top-left`/`top-right`/`bottom-left`/`bottom-right` |
| emphasis   | no       | string | `"primary"` or `"secondary"`. See schema.                    |
| status     | no       | string | `"success"`/`"normal"`/`"warning"`/`"critical"`. See schema. |

- Assignment is by **category** (which quadrant), never by `[x, y]` coordinates — the engine lays
  items out within the cell. This preserves the no-coordinates principle.
- `quadrant` references the position slot, so it is independent of whether quadrants were declared
  with explicit `position` or in index order.
- At most **6 items per quadrant** (legibility). When a quadrant has items, its `label` is rendered
  as a header at the top of the cell and the items are listed below.

## Rendering rules

- The diagram is a 2×2 grid divided by a horizontal and vertical axis line.
- Each quadrant occupies one cell of the grid and displays its label (centered when empty, as a top
  header when it has items).
- `x_axis` is rendered below the horizontal center line.
- `y_axis` is rendered to the left of the vertical center line, rotated 90°.
- An axis end (`x_low`, `x_high`, `y_low`, `y_high`) is rendered at its end of the axis when the
  declaration names it and not otherwise — the engine adds no "Low" / "High" of its own, so a matrix
  whose axes have no order (a confusion matrix) says nothing about direction. A name longer than
  18% of its axis is cut with "…" and reported as `label_truncated`.
- A quadrant label too long for its cell wraps onto up to three lines, then shrinks, and is cut with
  "…" only when it still does not fit.
- Exactly 4 quadrants are required; more or fewer is a parse error.

## Example

```declart
kind = "matrix"
title = "Eisenhower Matrix"
x_axis = "Importance"
y_axis = "Urgency"

[[quadrants]]
label = "Do First"

[[quadrants]]
label = "Schedule"

[[quadrants]]
label = "Delegate"

[[quadrants]]
label = "Eliminate"
```

## Item placement example (BCG)

```declart
kind = "matrix"
title = "BCG Growth-Share Matrix"
x_axis = "Market Share"
y_axis = "Market Growth"

[[quadrants]]
label = "Stars"
position = "top-right"

[[quadrants]]
label = "Question Marks"
position = "top-left"

[[quadrants]]
label = "Cash Cows"
position = "bottom-right"

[[quadrants]]
label = "Dogs"
position = "bottom-left"

[[items]]
label = "Product A"
quadrant = "top-right"
status = "success"

[[items]]
label = "Product B"
quadrant = "top-left"
status = "warning"

[[items]]
label = "Product C"
quadrant = "bottom-left"
status = "critical"
```

<!-- limits:start — generated; do not edit by hand -->
## Label capacity

How long a label can be before the engine sets it smaller, wraps it, or cuts it short with "…". Each number is measured by rendering a small reference declaration with a growing label and reading the diagnostics `render_detailed` returns, so the table always agrees with them. Lengths are in characters written without spaces: Hangul syllables are one em wide, Latin lowercase letters about half that. **unchanged** is the longest label shown at the usual size on one line; **whole** is the longest shown without "…". A slot's width depends on its siblings, so read a number as a guide for the reference declaration named in the second column and use `declart validate --strict` for the declaration itself.

A dash means the engine reports nothing for the slot up to 120 characters: the slot holds more than that, or the picture grows with the label and a very long one gives a very wide picture.

| Slot | Measured in | Hangul (unchanged / whole) | Latin (unchanged / whole) |
|------|-------------|----------------------------|---------------------------|
| `quadrants[].label` | 4 quadrants | 36 / 54 | 72 / 100 |
| `title` | 4 quadrants | 26 / 68 | 99 / — |

<!-- limits:end -->

<!-- schema:start — generated; do not edit by hand -->
## Schema

What a declaration of this kind may contain, as `declart schema` and `schema()` report it. The value lists and counts are the ones the parser checks, and a test holds every field, count and rule to the parser in both directions, so a declaration written to this page parses. The prose above is the explanation; this is the reference.

**Fields**

| Field | Type | Required | Values / meaning |
|-------|------|----------|------------------|
| `kind` | enum | yes | `matrix` |
| `title` | string | no |  |
| `lang` | enum | no | `en`, `ko` — language of the text equivalent (`<title>`, `<desc>`) and the SVG root's `lang`; a regional tag such as `ko-KR` is accepted, English when omitted |
| `x_axis` | string | yes |  |
| `y_axis` | string | yes |  |
| `x_low` | string | no |  |
| `x_high` | string | no |  |
| `y_low` | string | no |  |
| `y_high` | string | no |  |

**`quadrants`** — exactly 4 elements

| Field | Type | Required | Values / meaning |
|-------|------|----------|------------------|
| `label` | string | yes |  |
| `emphasis` | enum | no | `primary`, `secondary` |
| `status` | enum | no | `success`, `normal`, `warning`, `critical` |
| `position` | enum | no | `top-left`, `top-right`, `bottom-left`, `bottom-right` |

**`items`** — any number of elements

| Field | Type | Required | Values / meaning |
|-------|------|----------|------------------|
| `label` | string | yes |  |
| `emphasis` | enum | no | `primary`, `secondary` |
| `status` | enum | no | `success`, `normal`, `warning`, `critical` |
| `quadrant` | enum | yes | `top-left`, `top-right`, `bottom-left`, `bottom-right` |

**Rules**

- when any quadrant has a `position`, every quadrant has one and each is used once
- at most 6 items go in one quadrant

<!-- schema:end -->
