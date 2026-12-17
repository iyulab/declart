# Venn

A Venn diagram. Two or three overlapping circles represent sets. Intersection regions may be labeled. Used for showing set relationships, similarities, and differences. In the `tradeoff` view the three sets are qualities of which any two can be had together, never all three.

## Fields

| Field          | Required | Type                | Description                                    |
|----------------|----------|---------------------|------------------------------------------------|
| kind           | yes      | `"venn"`            | Must be exactly `"venn"`                       |
| view           | no       | string              | `"overlap"` (default) or `"tradeoff"`          |
| title          | no       | string              | Title rendered above the diagram               |
| sets           | yes      | array of Set        | 2 or 3 sets required                           |
| intersections  | no       | array of Intersection | Labeled regions in the overlap areas         |

## Set fields

| Field | Required | Type   | Description               |
|-------|----------|--------|---------------------------|
| label | yes      | string | Name of the set, unique   |

## Intersection fields

| Field | Required | Type         | Description                                                  |
|-------|----------|--------------|--------------------------------------------------------------|
| sets  | yes      | array of string | Labels of the two or more different sets whose overlap this names. No two intersections name the same sets |
| label | yes      | string       | Text displayed in the overlap region                         |

## View values

| value      | Meaning |
|------------|---------|
| `overlap`  | Overlapping circles: things may belong to every set at once |
| `tradeoff` | A triangle: choose two of three. Exactly 3 sets, and each intersection names exactly 2 of them. A side without an intersection is a plain line |

Three things that are needed *together* are not a trade-off, even when they are usually drawn as a triangle (confidentiality, integrity and availability): use `hub_spoke` with what they make up in the center.

## Rendering rules — overlap

- Circles are arranged to overlap: two sets side-by-side; three sets in a triangle.
- Each circle is rendered with partial opacity so overlaps are visible.
- Set labels appear near the outer edge of each circle (non-overlapping region).
- Intersection labels appear in the center of the overlap region.
- Exactly 2 or 3 sets are required; other counts are a parse error.

## Rendering rules — tradeoff

- The first set stands at the top, the second at the lower right, the third at the lower left.
- The label of an intersection stands outside the side between its two sets.

## Example

```declart
kind = "venn"
title = "Skills Overlap"

[[sets]]
label = "Design"

[[sets]]
label = "Engineering"

[[intersections]]
sets = ["Design", "Engineering"]
label = "UX Engineering"
```

## Example — tradeoff view

```declart
kind = "venn"
view = "tradeoff"
title = "CAP theorem"

[[sets]]
label = "Consistency"

[[sets]]
label = "Availability"

[[sets]]
label = "Partition tolerance"

[[intersections]]
sets = ["Consistency", "Partition tolerance"]
label = "Refuse some requests"

[[intersections]]
sets = ["Availability", "Partition tolerance"]
label = "Answer with older data"
```

<!-- limits:start — generated; do not edit by hand -->
## Label capacity

How long a label can be before the engine sets it smaller, wraps it, or cuts it short with "…". Each number is measured by rendering a small reference declaration with a growing label and reading the diagnostics `render_detailed` returns, so the table always agrees with them. Lengths are in characters written without spaces: Hangul syllables are one em wide, Latin lowercase letters about half that. **unchanged** is the longest label shown at the usual size on one line; **whole** is the longest shown without "…". A slot's width depends on its siblings, so read a number as a guide for the reference declaration named in the second column and use `declart validate --strict` for the declaration itself.

A dash means the engine reports nothing for the slot up to 120 characters: the slot holds more than that, or the picture grows with the label and a very long one gives a very wide picture.

### `overlap`

| Slot | Measured in | Hangul (unchanged / whole) | Latin (unchanged / whole) |
|------|-------------|----------------------------|---------------------------|
| `sets[].label` | 2 sets | 15 / 21 | 28 / 44 |
| `intersections[].label` | 2 sets | 42 / 51 | 81 / 99 |
| `title` | 2 sets | 27 / 70 | 51 / — |

### `tradeoff`

| Slot | Measured in | Hangul (unchanged / whole) | Latin (unchanged / whole) |
|------|-------------|----------------------------|---------------------------|
| `sets[].label` | 3 sets | 30 / 42 | 58 / 81 |
| `intersections[].label` | 3 sets | 30 / 45 | 59 / 84 |
| `title` | 3 sets | 50 / 64 | 95 / — |

<!-- limits:end -->

<!-- schema:start — generated; do not edit by hand -->
## Schema

What a declaration of this kind may contain, as `declart schema` and `schema()` report it. The value lists and counts are the ones the parser checks, and a test holds every field, count and rule to the parser in both directions, so a declaration written to this page parses. The prose above is the explanation; this is the reference.

### `overlap`

**Fields**

| Field | Type | Required | Values / meaning |
|-------|------|----------|------------------|
| `kind` | enum | yes | `venn` |
| `view` | enum | no | `overlap`, `tradeoff` |
| `title` | string | no |  |
| `lang` | enum | no | `en`, `ko` — language of the text equivalent (`<title>`, `<desc>`) and the SVG root's `lang`; a regional tag such as `ko-KR` is accepted, English when omitted |

**`sets`** — 2 to 3 elements

| Field | Type | Required | Values / meaning |
|-------|------|----------|------------------|
| `label` | string | yes |  |

**`intersections`** — any number of elements

| Field | Type | Required | Values / meaning |
|-------|------|----------|------------------|
| `sets` | string[] | yes | the labels of the sets that overlap |
| `label` | string | yes |  |

**Rules**

- set labels are unique
- an intersection names two or more different sets, by label
- no two intersections name the same sets

### `tradeoff`

**Fields**

| Field | Type | Required | Values / meaning |
|-------|------|----------|------------------|
| `kind` | enum | yes | `venn` |
| `view` | enum | no | `overlap`, `tradeoff` |
| `title` | string | no |  |
| `lang` | enum | no | `en`, `ko` — language of the text equivalent (`<title>`, `<desc>`) and the SVG root's `lang`; a regional tag such as `ko-KR` is accepted, English when omitted |

**`sets`** — exactly 3 elements

| Field | Type | Required | Values / meaning |
|-------|------|----------|------------------|
| `label` | string | yes |  |

**`intersections`** — any number of elements

| Field | Type | Required | Values / meaning |
|-------|------|----------|------------------|
| `sets` | string[] | yes | the labels of the two sets that go together |
| `label` | string | yes |  |

**Rules**

- set labels are unique
- an intersection names exactly two different sets, by label
- no two intersections name the same sets

<!-- schema:end -->
