# Stack Kind — Specification

## Purpose

Two or three layered structures side by side, and which layers of one correspond to which layers of another: protocol suites, architectures before and after, who runs what. A single list of layers is a `tier`; components joined by links are a `system`; text against criteria is a `comparison`.

## TOML Schema

```
kind = "stack"
title = <string>?             # optional diagram title

[[stacks]]                    # 2 or 3, from left to right
label = <string>              # unique

[[layers]]                    # listed from the top of the stack to the bottom
stack = <string>              # the label of the stack the layer is in
label = <string>
covers = [<string>, ...]      # optional; layers of the first stack this one corresponds to
emphasis = "primary" | "secondary"   # optional
```

### Constraints

| Constraint | Rule |
|-----------|------|
| Stacks | 2–3, with different labels |
| Layers | 1–8 in each stack; the labels of the first stack's layers are unique |
| `covers` | One or more layers of the first stack that follow one another. The first stack itself has none |
| All or none | In a stack where one layer has `covers`, every layer has it — the height of the others would have nothing to follow |
| Order | What a layer covers lies below what the layer before it covers. A layer of the first stack may be covered by none |

## Rendering Specification

- **Height is a result, not a setting.** A layer is as tall as the layers it covers and level with them. A stack without `covers` has layers of one row each, standing on the same floor as the first stack, so a layer it lacks shows as an empty place at the top
- **Width**: each stack as wide as its longest label, from 140px to 240px. A longer label wraps onto up to three lines, then shrinks, and is cut with `…` only when it still does not fit
- **Color** goes by height, so layers at the same level have the same color
- **Emphasis**: a `primary` layer is bold with an inner outline; a `secondary` one is paler

## Example

```declart
kind = "stack"
title = "Two Views of a Network"

[[stacks]]
label = "OSI"

[[stacks]]
label = "TCP/IP"

[[layers]]
stack = "OSI"
label = "Application"

[[layers]]
stack = "OSI"
label = "Presentation"

[[layers]]
stack = "OSI"
label = "Session"

[[layers]]
stack = "OSI"
label = "Transport"

[[layers]]
stack = "OSI"
label = "Network"

[[layers]]
stack = "OSI"
label = "Data link"

[[layers]]
stack = "OSI"
label = "Physical"

[[layers]]
stack = "TCP/IP"
label = "Application layer"
covers = ["Application", "Presentation", "Session"]

[[layers]]
stack = "TCP/IP"
label = "Transport layer"
covers = ["Transport"]

[[layers]]
stack = "TCP/IP"
label = "Internet layer"
covers = ["Network"]

[[layers]]
stack = "TCP/IP"
label = "Link layer"
covers = ["Data link", "Physical"]
```

### Without a correspondence

```declart
kind = "stack"
title = "Virtual Machine and Container"

[[stacks]]
label = "Virtual machine"

[[stacks]]
label = "Container"

[[layers]]
stack = "Virtual machine"
label = "App"

[[layers]]
stack = "Virtual machine"
label = "Libraries"

[[layers]]
stack = "Virtual machine"
label = "Guest OS"

[[layers]]
stack = "Virtual machine"
label = "Hypervisor"

[[layers]]
stack = "Virtual machine"
label = "Server"

[[layers]]
stack = "Container"
label = "App"

[[layers]]
stack = "Container"
label = "Libraries"

[[layers]]
stack = "Container"
label = "Container engine"

[[layers]]
stack = "Container"
label = "Server"
```

## Example Files

- `valid/osi_tcp_ip.toml` — layers that cover one, two or three of the first stack
- `valid/without_covers.toml` — stacks of different heights on one floor
- `valid/three_stacks.toml` — three stacks, with emphasis
- `valid/basic.json` — JSON format
- `invalid/one_stack.toml` → error that points to `tier`
- `invalid/unknown_stack.toml`, `invalid/too_many_layers.toml` → error
- `invalid/covers_gap.toml`, `invalid/covers_some_layers.toml`, `invalid/covers_out_of_order.toml` → error

<!-- limits:start — generated; do not edit by hand -->
## Label capacity

How long a label can be before the engine sets it smaller, wraps it, or cuts it short with "…". Each number is measured by rendering a small reference declaration with a growing label and reading the diagnostics `render_detailed` returns, so the table always agrees with them. Lengths are in characters written without spaces: Hangul syllables are one em wide, Latin lowercase letters about half that. **unchanged** is the longest label shown at the usual size on one line; **whole** is the longest shown without "…". A slot's width depends on its siblings, so read a number as a guide for the reference declaration named in the second column and use `declart validate --strict` for the declaration itself.

A dash means the engine reports nothing for the slot up to 120 characters: the slot holds more than that, or the picture grows with the label and a very long one gives a very wide picture.

| Slot | Measured in | Hangul (unchanged / whole) | Latin (unchanged / whole) |
|------|-------------|----------------------------|---------------------------|
| `stacks[].label` | 2 stacks, 2 layers each | 42 / 57 | 78 / 110 |
| `layers[].label` | 2 stacks, 2 layers each | 45 / 63 | 85 / — |
| `title` | 2 stacks, 2 layers each | 50 / 64 | 95 / — |

<!-- limits:end -->

<!-- schema:start — generated; do not edit by hand -->
## Schema

What a declaration of this kind may contain, as `declart schema` and `schema()` report it. The value lists and counts are the ones the parser checks, and a test holds every field, count and rule to the parser in both directions, so a declaration written to this page parses. The prose above is the explanation; this is the reference.

**Fields**

| Field | Type | Required | Values / meaning |
|-------|------|----------|------------------|
| `kind` | enum | yes | `stack` |
| `title` | string | no |  |
| `lang` | enum | no | `en`, `ko` — language of the text equivalent (`<title>`, `<desc>`) and the SVG root's `lang`; a regional tag such as `ko-KR` is accepted, English when omitted |

**`stacks`** — 2 to 3 elements

| Field | Type | Required | Values / meaning |
|-------|------|----------|------------------|
| `label` | string | yes |  |

**`layers`** — 2 or more elements

| Field | Type | Required | Values / meaning |
|-------|------|----------|------------------|
| `stack` | reference | yes | the label of the stack the layer is in; a stack's layers are listed from top to bottom |
| `label` | string | yes |  |
| `covers` | string[] | no | the labels of the layers of the first stack this one corresponds to |
| `emphasis` | enum | no | `primary`, `secondary` |

**Rules**

- stack labels are unique, and so are the labels of the first stack's layers
- `stack` names the label of a stack
- every stack has 1 to 8 layers
- `covers` lists layers of the first stack that follow one another, each once
- no layer of the first stack has `covers`; in another stack every layer has it or none does
- what a layer covers lies below what the layer before it in its stack covers

<!-- schema:end -->
