# Fields Kind — Specification

## Purpose

One thing divided without gaps into parts, in order: a packet header, an instruction format, an address, a code word. The steps of a `flow` do not add up to a whole, the levels of a `tier` have no length, and the cells of a `comparison` do not run on from row to row.

## TOML Schema

```
kind = "fields"
title = <string>?             # optional diagram title
word = <integer>?             # optional; the length of a row

[[fields]]                    # 2 to 24, in order
label = <string>              # may repeat
length = <integer>?           # 1 or more; on every field or on none
emphasis = "primary" | "secondary"   # optional
```

### Constraints

| Constraint | Rule |
|-----------|------|
| Fields | 2–24 |
| `length` | On every field or on none. When the others have it the **last** field may lack it: its length is open (options, data) |
| `word` | The unit the format is aligned to. Only with `length`, and at most 16 rows |
| Rows | With `word`, a field ends inside its row, or starts a row and fills whole rows (128 in rows of 32). No row is left short. A last field of open length takes a row of its own |

The error for a row that does not add up says which row it is and by how much, so a wrong length does not turn into a plausible picture. A format with a field that is not a whole number of rows, such as 48 in rows of 32, takes a shorter `word` (16) or none.

A `length` has no unit. When the unit matters, say it in `title`.

## Rendering Specification

- **Width is a result, not a setting.** With `word` every width is in exact proportion to the length, so the rows line up, and a field of several rows is one tall box. Without `word` all fields stand in one row, and a short field stays wide enough for its label
- Without `length` the fields are equally wide: only the order is shown
- The length is written under the label, so nothing has to be read from the width
- A field of open length has a dashed edge and no number
- **Emphasis**: a `primary` field is bold on the strong color; a `secondary` one is paler
- Positions (bit numbers) are not drawn: some formats count from the left and some from the right

## Example

```declart
kind = "fields"
title = "IPv6 header (bits)"
word = 32

[[fields]]
label = "Version"
length = 4

[[fields]]
label = "Traffic class"
length = 8

[[fields]]
label = "Flow label"
length = 20

[[fields]]
label = "Payload length"
length = 16

[[fields]]
label = "Next header"
length = 8

[[fields]]
label = "Hop limit"
length = 8

[[fields]]
label = "Source address"
length = 128

[[fields]]
label = "Destination address"
length = 128
```

## Example — order only

```declart
kind = "fields"
title = "(7,4) Hamming code"

[[fields]]
label = "p1"
emphasis = "primary"

[[fields]]
label = "p2"
emphasis = "primary"

[[fields]]
label = "d1"

[[fields]]
label = "p3"
emphasis = "primary"

[[fields]]
label = "d2"

[[fields]]
label = "d3"

[[fields]]
label = "d4"
```

<!-- limits:start — generated; do not edit by hand -->
## Label capacity

How long a label can be before the engine sets it smaller, wraps it, or cuts it short with "…". Each number is measured by rendering a small reference declaration with a growing label and reading the diagnostics `render_detailed` returns, so the table always agrees with them. Lengths are in characters written without spaces: Hangul syllables are one em wide, Latin lowercase letters about half that. **unchanged** is the longest label shown at the usual size on one line; **whole** is the longest shown without "…". A slot's width depends on its siblings, so read a number as a guide for the reference declaration named in the second column and use `declart validate --strict` for the declaration itself.

A dash means the engine reports nothing for the slot up to 120 characters: the slot holds more than that, or the picture grows with the label and a very long one gives a very wide picture.

| Slot | Measured in | Hangul (unchanged / whole) | Latin (unchanged / whole) |
|------|-------------|----------------------------|---------------------------|
| `fields[].label` | 4 fields, 2 to a row | 33 / — | 64 / — |
| `title` | 4 fields, 2 to a row | 27 / 70 | 52 / — |

<!-- limits:end -->

<!-- schema:start — generated; do not edit by hand -->
## Schema

What a declaration of this kind may contain, as `declart schema` and `schema()` report it. The value lists and counts are the ones the parser checks, and a test holds every field, count and rule to the parser in both directions, so a declaration written to this page parses. The prose above is the explanation; this is the reference.

**Fields**

| Field | Type | Required | Values / meaning |
|-------|------|----------|------------------|
| `kind` | enum | yes | `fields` |
| `title` | string | no |  |
| `lang` | enum | no | `en`, `ko` — language of the text equivalent (`<title>`, `<desc>`) and the SVG root's `lang`; a regional tag such as `ko-KR` is accepted, English when omitted |
| `word` | integer | no | the length of a row; without it all fields stand in one row |

**`fields`** — 2 to 24 elements

| Field | Type | Required | Values / meaning |
|-------|------|----------|------------------|
| `label` | string | yes |  |
| `length` | integer | no | how much of the whole the field takes, in any one unit |
| `emphasis` | enum | no | `primary`, `secondary` |

**Rules**

- `length` and `word` are 1 or more
- `length` is on every field or on none; when the others have it the last may lack it (an open length)
- `word` is given only when the fields have a `length`
- with `word`, a field ends inside its row, or starts a row and fills whole rows; no row is left short, and a field with an open length takes a row of its own
- `word` makes at most 16 rows

<!-- schema:end -->
