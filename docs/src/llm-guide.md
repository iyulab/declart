# Using Claude or GPT to Generate Declart Diagrams

Declart's TOML format is designed for LLM generation. The structure is explicit and validated — an LLM can produce a well-formed diagram in one shot, and `declart validate` catches any mistakes before rendering.

<button onclick="(async()=>{const b=this;try{b.textContent='⏳ Loading...';const r=await fetch('https://raw.githubusercontent.com/iyulab/declart/main/docs/src/llm-guide.md');const t=await r.text();await navigator.clipboard.writeText(t);b.textContent='✅ Copied!';}catch(e){b.textContent='❌ Failed: '+e.message;}setTimeout(()=>b.textContent='📋 Copy to clipboard',3000);})()" style="margin:0.5em 0 1.5em;padding:6px 14px;cursor:pointer;border-radius:4px;border:1px solid currentColor;background:transparent;font-size:0.9em;opacity:0.85">📋 Copy to clipboard</button>

## Why Declart works well with LLMs

- **No layout decisions**: the LLM only writes content (labels, structure). The engine handles all visual choices.
- **Strict schema**: `deny_unknown_fields` means invalid keys are caught immediately. The LLM cannot silently produce a broken diagram.
- **Explicit kind**: the `kind` field tells the parser exactly what to expect. No ambiguity.
- **Short format**: a typical diagram is 5–20 lines of TOML.

## Kind and View

Declart v0.16+ uses a two-level structure:

- **`kind`** — the data contract (determines which fields are valid)
- **`view`** — the semantic intent (determines how the engine renders it)

| kind | views | Notes |
|------|-------|-------|
| `flow` | `process` (default), `cycle`, `funnel`, `swimlane` | `view` optional — defaults to `process`. `swimlane` requires an `actor` per item |
| `tier` | `pyramid` (default), `concentric` | Ranked levels (`pyramid`) or nested rings / onion (`concentric`) — `view` optional |
| `hierarchy` | `org_chart`, `fishbone`, `mind_map`, `decision` | `view` optional — `org_chart`/`fishbone` auto-selected by root count; `mind_map` and `decision` must be explicit |
| `timeline` | `calendar` (default), `ordinal` | `ordinal` when the order is known but not the dates |
| `matrix` | — | No view field |
| `hub_spoke` | — | No view field |
| `venn` | `overlap`, `tradeoff` | `view` optional — `overlap` default |
| `comparison` | — | No view field |
| `state` | — | No view field. States + directed transitions |
| `system` | — | No view field. Nodes in nested groups + labelled links. At most 16 nodes, 6 groups, 24 links |
| `stack` | — | No view field. 2–3 stacks of layers side by side; `covers` says which layers correspond |
| `fields` | — | No view field. One thing divided in order into parts with a `length`; `word` is the length of a row |

## Workflow

```
1. Prompt LLM → TOML output
2. declart validate diagram.toml   # catches errors with clear messages
3. declart render diagram.toml     # produces SVG
```

If `validate` fails, paste the error message back to the LLM and ask it to fix the specific field.

A declaration can be valid and still not fit: a label too long for its slot is cut short with "…" in the picture. `declart validate --strict` (and `declart render --strict`, which then writes nothing) fails on that, and its message names each label and what to change, so the loop above closes without anyone looking at the SVG.

To write labels that fit in the first place, ask for the limits: `declart limits state` (Node `limits('state')`) lists how many Hangul and Latin characters each label slot takes before the engine changes it. The same tables are at the end of every kind's page in the spec.

To write the declaration itself without guessing at a field, ask for the schema: `declart schema flow --view swimlane` (Node `schema('flow', 'swimlane')`) lists the fields with their types and allowed values, how many elements each collection takes, and the rules between fields. Every kind's page in the spec ends with the same reference.

---

## Prompt Templates

### Tier (Pyramid) — Hierarchies, priority layers

**Prompt**: *"Generate a Declart TOML diagram showing Maslow's hierarchy of needs as a pyramid. Use kind = 'tier', include a title, and list the 5 levels as items from top (apex) to bottom (base)."*

```toml
kind = "tier"
title = "Maslow's Hierarchy of Needs"

[[items]]
label = "Self-Actualization"

[[items]]
label = "Esteem"

[[items]]
label = "Love & Belonging"

[[items]]
label = "Safety"

[[items]]
label = "Physiological"
emphasis = "primary"
```

---

### Tier (Concentric) — Nested layers, onion model

**Prompt**: *"Generate a Declart diagram of Clean Architecture as nested layers. Use kind = 'tier' and view = 'concentric', listing items from the innermost core outward."*

```toml
kind = "tier"
view = "concentric"
title = "Clean Architecture Layers"

[[items]]
label = "Entities"

[[items]]
label = "Use Cases"

[[items]]
label = "Interface Adapters"

[[items]]
label = "Frameworks & Drivers"
```

> **Rule**: item order reads inner → outer. The first item is the innermost core; each later item is a ring enclosing it. Use `concentric` for containment / dependency (architecture layers, stakeholder rings); use `pyramid` for ranking / priority.

---

### Process — Sequential steps, workflows

**Prompt**: *"Create a Declart TOML diagram for a 4-step CI/CD pipeline. Use kind = 'flow' (process view is the default)."*

```toml
kind = "flow"
title = "CI/CD Pipeline"

[[items]]
label = "Build"

[[items]]
label = "Test"
emphasis = "primary"

[[items]]
label = "Stage"

[[items]]
label = "Deploy"
```

---

### Cycle — Closed loops, PDCA, lifecycles

**Prompt**: *"Generate a Declart TOML diagram for the PDCA improvement cycle. Use kind = 'flow' and view = 'cycle'."*

```toml
kind = "flow"
view = "cycle"
title = "PDCA Cycle"

[[items]]
label = "Plan"

[[items]]
label = "Do"

[[items]]
label = "Check"

[[items]]
label = "Act"
```

---

### Matrix 2×2 — Prioritization, Eisenhower

**Prompt**: *"Create an Eisenhower Matrix in Declart TOML with x_axis = 'Importance' and y_axis = 'Urgency'."*

```toml
kind = "matrix"
title = "Eisenhower Matrix"
x_axis = "Importance"
y_axis = "Urgency"
x_low = "Low"      # optional: name the ends of an axis that has an order
x_high = "High"    # an axis end that is not named is not labelled
y_low = "Low"
y_high = "High"

[[quadrants]]
label = "Do First"
position = "top-right"
emphasis = "primary"

[[quadrants]]
label = "Schedule"
position = "top-left"

[[quadrants]]
label = "Delegate"
position = "bottom-right"

[[quadrants]]
label = "Eliminate"
position = "bottom-left"
```

> **Note**: Use `position` to explicitly place quadrants. Valid values: `top-left`, `top-right`, `bottom-left`, `bottom-right`.

**Item placement (BCG / Gartner)**: add an optional `[[items]]` array to classify items into
quadrants. Each item needs a `quadrant` (one of the four positions) and may carry `emphasis`/`status`.
Assignment is by category, never coordinates. Max 6 items per quadrant.

```toml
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
quadrant = "bottom-left"
status = "critical"
```

---

### Hub-and-Spoke — Central concept with related items

**Prompt**: *"Make a Declart hub-and-spoke diagram with 'Cloud Architecture' as the center and 5 services as spokes."*

```toml
kind = "hub_spoke"
title = "Cloud Architecture"
center = "API Gateway"

[[spokes]]
label = "Auth Service"

[[spokes]]
label = "User DB"

[[spokes]]
label = "Payment"

[[spokes]]
label = "Notifications"

[[spokes]]
label = "Analytics"
```

---

### Venn — Set intersections, overlapping groups

**Prompt**: *"Generate a 2-set Venn diagram showing the overlap between 'Frontend Skills' and 'Backend Skills'."*

```toml
kind = "venn"
title = "Full-Stack Skills"

[[sets]]
label = "Frontend"

[[sets]]
label = "Backend"

[[intersections]]
sets = ["Frontend", "Backend"]
label = "TypeScript"
```

---

### Trade-off — Choose two of three

**Prompt**: *"Create a Declart trade-off triangle for the CAP theorem. Use kind = 'venn' and view = 'tradeoff'."*

```toml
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

> **Rule**: exactly 3 sets; each intersection names exactly 2 of them, and may be left out. For three things that are needed together use `hub_spoke`.

---

### Timeline — Milestones and periods

**Prompt**: *"Create a Declart timeline of 5 product launch milestones in 2024, using ISO dates."*

```toml
kind = "timeline"
title = "Product Launch 2024"

[[events]]
date = "2024-01-15"
label = "Alpha"

[[events]]
date = "2024-03-01"
label = "Beta"

[[events]]
date = "2024-06-01"
label = "RC1"

[[events]]
date = "2024-09-15"
label = "GA"

[[events]]
date = "2024-12-01"
label = "v2 Plan"
```

> **Rule**: dates accept `YYYY`, `YYYY-MM`, or `YYYY-MM-DD`. Partial forms are placed at the start of that year/month. Declart sorts events automatically.

**Prompt**: *"Create a Declart roadmap for 2024 with a kickoff milestone, overlapping beta and pilot phases, and a GA launch."*

```toml
kind = "timeline"
title = "Product Roadmap 2024"

[[events]]
date = "2024-01-15"
label = "Kickoff"

[[events]]
start = "2024-02"
end = "2024-04"
label = "Private Beta"

[[events]]
start = "2024-03"
end = "2024-09"
label = "Enterprise Pilot"

[[events]]
date = "2024-07-01"
label = "GA Launch"
```

> **Rule**: an event is a milestone (`date`) **or** a period (`start` + `end`) — never both. `end` is inclusive: `end = "2024-04"` runs through April 30. Periods render as bars below the axis and overlapping periods stack automatically. An event may carry `emphasis` and `status` like items in other kinds (a milestone gets a marker beside its label, a period a marker in its bar). There are no dependency or progress fields — timeline is a qualitative roadmap, not a Gantt scheduler.

When there is an order but no calendar date, use `view = "ordinal"`. A `date` is then the name of a place in the order, and a period's `start` and `end` name two of those dates:

```toml
kind = "timeline"
view = "ordinal"

[[events]]
date = "First"
label = "Vacuum tubes"

[[events]]
date = "Second"
label = "Transistors"

[[events]]
start = "First"
end = "Second"
label = "Central computing"
```

---

### Fishbone / Ishikawa — Root cause analysis

**Prompt**: *"Generate a Declart fishbone diagram where the effect is 'Slow API Response' with 4 cause categories and sub-causes. Use kind = 'hierarchy' and view = 'fishbone'. Each cause category is a root node; sub-causes have parent = the category label."*

```toml
kind = "hierarchy"
view = "fishbone"
title = "Slow API Response"

[[nodes]]
label = "Database"

[[nodes]]
label = "Missing indexes"
parent = "Database"

[[nodes]]
label = "N+1 queries"
parent = "Database"

[[nodes]]
label = "Network"

[[nodes]]
label = "High latency"
parent = "Network"

[[nodes]]
label = "Code"

[[nodes]]
label = "Blocking I/O"
parent = "Code"

[[nodes]]
label = "Infrastructure"
```

> **Structure**: Root nodes (no `parent`) become cause categories on the spine. Child nodes become sub-causes. The `effect` field is rendered as the spine-end effect label; if `effect` is omitted, `title` is used as fallback.
>
> **Limit**: 2–20 root nodes (cause categories). Recommend 8 or fewer for readability.

---

### Org Chart — Hierarchical trees

**Prompt**: *"Create a Declart org chart for a small engineering team with a CTO at the top. Use kind = 'hierarchy'. With a single root node, the engine automatically renders as an org chart."*

```toml
kind = "hierarchy"
title = "Engineering Team"

[[nodes]]
label = "CTO"

[[nodes]]
label = "Frontend Lead"
parent = "CTO"

[[nodes]]
label = "Backend Lead"
parent = "CTO"

[[nodes]]
label = "FE Developer"
parent = "Frontend Lead"

[[nodes]]
label = "BE Developer"
parent = "Backend Lead"
```

> **Rule**: exactly one root node (no `parent`). `parent` references another node's `id` (preferred) or `label`. For stable references that survive label renames, add `id = "stable-key"` to each node and use that in `parent`. To explicitly select the view: `view = "org_chart"`.

---

### Funnel — Conversion funnels, sales pipelines

**Prompt**: *"Generate a Declart funnel for a 5-stage sales pipeline. Use kind = 'flow' and view = 'funnel'."*

```toml
kind = "flow"
view = "funnel"
title = "Sales Pipeline"

[[items]]
label = "Leads"

[[items]]
label = "Qualified"

[[items]]
label = "Proposal"

[[items]]
label = "Negotiation"

[[items]]
label = "Closed Won"
emphasis = "primary"
```

> **Limit**: 2–10 stages.

---

### Comparison — Feature matrices, trade-off tables

**Prompt**: *"Generate a Declart comparison table for three JavaScript frameworks across four criteria."*

```toml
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

[[rows]]
label = "Svelte"
cells = ["★★★★★", ""]
```

> **Limits**: 1–20 rows, 1–16 columns. `cells` lists one text per column, in the order of `[[columns]]`; write `""` for an empty cell. A row with too few or too many cells is an error. `[[columns]]` and `[[rows]]` take `emphasis`.

---

### Swimlane — Cross-actor process flows

**Prompt**: *"Generate a Declart swimlane diagram for an order-processing flow across Customer, System, and Payment Gateway. Use kind = 'flow' and view = 'swimlane'. Each item needs an `actor`."*

```toml
kind = "flow"
view = "swimlane"
title = "Order Processing"

[[items]]
actor = "Customer"
label = "Place Order"

[[items]]
actor = "System"
label = "Check Inventory"

[[items]]
actor = "Payment Gateway"
label = "Process Payment"

[[items]]
actor = "System"
label = "Confirm Order"
```

> **Rule**: every item requires an `actor`; at least 2 distinct actors. Items are grouped into horizontal lanes by actor, ordered top→down. `actor` is ignored by all other flow views.

---

### Mind Map — Radial topic exploration

**Prompt**: *"Create a Declart mind map for Machine Learning concepts. Use kind = 'hierarchy' and view = 'mind_map' with a single root."*

```toml
kind = "hierarchy"
view = "mind_map"
title = "Machine Learning"

[[nodes]]
label = "ML Concepts"

[[nodes]]
label = "Supervised"
parent = "ML Concepts"

[[nodes]]
label = "Unsupervised"
parent = "ML Concepts"

[[nodes]]
label = "Classification"
parent = "Supervised"
```

> **Rule**: exactly one root node. `mind_map` must be set explicitly (never auto-selected). The root is centered; its subtree radiates outward. Use for learning maps, brainstorms, topic exploration.

---

### Decision — Questions that lead to a conclusion

**Prompt**: *"Create a Declart decision tree for choosing a test. Use kind = 'hierarchy' and view = 'decision'; give every node except the first question the `answer` that leads to it."*

```toml
kind = "hierarchy"
view = "decision"
title = "Which test should this change get?"

[[nodes]]
label = "Does it change what the user sees?"

[[nodes]]
label = "Does it depend on layout?"
parent = "Does it change what the user sees?"
answer = "yes"

[[nodes]]
label = "Does it change a public function?"
parent = "Does it change what the user sees?"
answer = "no"

[[nodes]]
label = "Browser test"
parent = "Does it depend on layout?"
answer = "yes"

[[nodes]]
label = "Unit test"
parent = "Does it depend on layout?"
answer = "no"

[[nodes]]
label = "Unit test"
parent = "Does it change a public function?"
answer = "yes"

[[nodes]]
label = "No new test"
parent = "Does it change a public function?"
answer = "no"
```

> **Rule**: exactly one root (the first question); every other node has an `answer`, and a question has two or more different ones. Labels may repeat; if `parent` would name a repeated label, give that node an `id`. Paths do not join again. Use for classification criteria and "which one should I use" guides.

---

### State — Lifecycle states and transitions

**Prompt**: *"Generate a Declart state diagram for an order lifecycle. Use kind = 'state' with states and directed transitions. Mark the start state with role = 'initial' and end states with role = 'terminal'."*

```toml
kind = "state"
title = "Order Lifecycle"

[[states]]
id = "pending"
label = "Pending"
role = "initial"

[[states]]
id = "processing"
label = "Processing"

[[states]]
id = "done"
label = "Completed"
role = "terminal"

[[states]]
id = "cancelled"
label = "Cancelled"
role = "terminal"

[[transitions]]
from = "pending"
to = "processing"
trigger = "Order Received"

[[transitions]]
from = "processing"
to = "done"
trigger = "Payment OK"

[[transitions]]
from = "processing"
to = "cancelled"
trigger = "Payment Failed"
type = "exception"
```

> **Rule**: at least 2 states. At most one `role = "initial"`; multiple `"terminal"` allowed. Reference states in `from`/`to` by `id` (preferred) or `label`. `trigger` is optional (unconditional transition); `type = "exception"` marks error paths. Self-loops (`from` = `to`) are valid.

---

### System — Components in boundaries, joined by links

**Prompt**: *"Generate a Declart system diagram for a zero trust architecture with a control plane and a data plane. Use kind = 'system' with groups, nodes (each in a group) and links between nodes. Use relation = 'indirect' for asynchronous or conditional links and role = 'store' for databases. Choose `system` only when the diagram has boundaries or links beyond a tree — a single line of steps is `flow`, a tree is `hierarchy`, one centre is `hub_spoke`."*

```toml
kind = "system"
title = "Zero Trust Architecture"

[[groups]]
id = "cp"
label = "Control plane"

[[groups]]
id = "dp"
label = "Data plane"

[[nodes]]
id = "pe"
label = "Policy engine"
group = "cp"

[[nodes]]
id = "pa"
label = "Policy administrator"
group = "cp"

[[nodes]]
id = "subject"
label = "Subject"
group = "dp"
role = "actor"

[[nodes]]
id = "pep"
label = "Policy enforcement point"
group = "dp"

[[nodes]]
id = "resource"
label = "Enterprise resource"
group = "dp"

[[links]]
from = "pe"
to = "pa"
direction = "both"

[[links]]
from = "subject"
to = "pep"

[[links]]
from = "pep"
to = "resource"

[[links]]
from = "pa"
to = "pep"
label = "allow / deny"

[[links]]
from = "pep"
to = "pa"
label = "access request"
relation = "indirect"
```

> **Rule**: at least 2 nodes; at most 16 nodes, 6 groups, 24 links (split a bigger diagram in two). Node and group `id`s share one namespace. `group` / `parent` name a group; groups nest at most two deep. A link's `from` / `to` name a node or a group, never an end and itself, never a group and something inside it. `direction` is `forward` (default), `both` or `none`; `relation` is `direct` (default) or `indirect`; `role` is `store`, `external` or `actor`. Never give coordinates or sizes.

---

### Stack — Layered structures side by side

**Prompt**: *"Generate a Declart stack diagram that sets the OSI model next to TCP/IP. Use kind = 'stack' with two `[[stacks]]`, list each stack's `[[layers]]` from top to bottom, and give every TCP/IP layer `covers` with the OSI layers it corresponds to."*

```toml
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

> **Rule**: 2 or 3 stacks, 1–8 layers each, listed from top to bottom. `covers` names layers of the **first** stack that follow one another; in a stack that uses it, every layer has it. Leave it out everywhere when the stacks only differ in their layers. Never give heights. One list of layers is a `tier`.

---

### Fields — One thing divided into parts

**Prompt**: *"Generate a Declart fields diagram of the IPv6 header. Use kind = 'fields' and word = 32, and list the `[[fields]]` in order with their `length` in bits."*

```toml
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

> **Rule**: 2–24 fields. `length` on all or none; only the last may lack it (an open length). `word` is the length of a row: every row must add up to it, and a longer field must start a row and fill whole rows. Never give widths; put the unit in `title`.

---

### Status signals — health / severity per item

**Prompt**: *"Generate a Declart flow showing a release pipeline where each step has a health status. Use the `status` field with values success / warning / critical / normal. `status` is orthogonal to `emphasis`."*

```toml
kind = "flow"
title = "Release Pipeline Health"

[[items]]
label = "Build"
status = "success"

[[items]]
label = "Test"
status = "warning"

[[items]]
label = "Deploy"
emphasis = "primary"
status = "critical"

[[items]]
label = "Monitor"
status = "normal"
```

> **Rule**: `status` ∈ `success` / `normal` / `warning` / `critical`. It is the "traffic-light"
> signal common in reports, and is **orthogonal to `emphasis`** — an item can be both `primary` and
> `critical`. The engine renders a corner marker dual-encoded by color **and** shape
> (success=circle, warning=triangle, critical=diamond), so it reads in monochrome and for colorblind
> users. `normal` and omitted `status` render no marker. Supported on `flow`, `tier`,
> `hub_spoke`, `matrix`, and `timeline` items. Declaring `status` on other kinds is a parse error.

---

## Tips for LLMs

| Rule | Detail |
|------|--------|
| `kind` is required | Always include it as the first field |
| `view` is optional | Omit to use the default; include to declare intent explicitly |
| No unknown fields | Don't add `color`, `style`, or other keys not in the spec |
| `emphasis` values | Only `"primary"` or `"secondary"` |
| `status` values | Only `"success"`, `"normal"`, `"warning"`, `"critical"`. Orthogonal to `emphasis`. Supported on `flow`, `tier`, `hub_spoke`, `matrix`, `timeline` |
| Flow views | `kind = "flow"` + `view`: `process` (default), `cycle`, `funnel`, `swimlane` |
| Swimlane actors | `view = "swimlane"` requires an `actor` on every item; ≥2 distinct actors |
| Tier views | `kind = "tier"` + `view`: `pyramid` (default and only) |
| Hierarchy nodes | `label` must be unique (it may repeat in `decision`); `parent` references `id` (preferred) or `label` of another node |
| Hierarchy `id` | Add `id = "key"` to nodes for stable `parent` references that survive label renames |
| Hierarchy views | `org_chart`, `fishbone`, `mind_map`, `decision`. 1 root → `org_chart`; 2+ roots → `fishbone` (auto). `mind_map` and `decision` must be explicit |
| Decision answers | `view = "decision"` requires an `answer` on every node but the root; a question has ≥2 answers, all different; ≤20 nodes |
| Fishbone `effect` | Rendered as the spine-end effect label; falls back to `title` if omitted |
| Matrix quadrants | Always exactly 4 `[[quadrants]]` entries |
| Matrix items | Optional `[[items]]` with `quadrant` (position) to classify into quadrants (BCG/Gartner). Max 6 per quadrant |
| Timeline dates | ISO 8601: `YYYY`, `YYYY-MM`, or `YYYY-MM-DD` (must be a real calendar date) |
| Timeline periods | `date` for a milestone, or `start` + `end` for a period (inclusive end) — not both |
| Timeline `ordinal` | `date` is a name, used once; events are ordered as declared; `start` and `end` must name a declared `date` |
| Venn sets | Only 2 or 3 sets supported; exactly 3 in `tradeoff` |
| Venn intersections | `sets` lists two or more different declared set labels; exactly two in `tradeoff`. One intersection per combination |
| Comparison cells | Each row has `cells = [...]`, exactly one text per `[[columns]]` entry in that order; `""` for an empty cell |
| State roles | At most one `role = "initial"`; multiple `"terminal"` allowed. `from`/`to` reference state `id` or `label` |

## Validating LLM Output

```bash
declart validate diagram.toml
```

Error messages include field names and hints:

```
invalid value `(missing)` for field `position`
  = hint: When any quadrant has position, all must specify it.
          Valid: top-left, top-right, bottom-left, bottom-right
```

Paste the error back to the LLM to get a corrected TOML.
