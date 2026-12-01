mod raw;

use crate::date::PartialDate;
use crate::error::DeclartError;
use crate::model::{
    ComparisonColumn, ComparisonDiagram, ComparisonRow, Diagram, Emphasis, FieldsDiagram,
    FieldsPart, FlowDiagram, FlowItem, FlowView, HierarchyDiagram, HierarchyNode, HierarchyView,
    HubSpokeDiagram, Item, LinkDirection, LinkRelation, MatrixDiagram, Stack, StackDiagram,
    StackLayer, StateDiagram, StateNode, StateRole, StateTransition, Status, SystemDiagram,
    SystemGroup, SystemLink, SystemNode, SystemRole, TierDiagram, TierView, TimelineDiagram,
    TimelineEvent, TimelineView, TimelineWhen, TransitionKind, VennDiagram, VennIntersection,
    VennSet, VennView,
};

pub fn parse(input: &str) -> Result<Diagram, DeclartError> {
    let probe: raw::KindProbe = toml::from_str(input)?;
    match probe.kind.as_str() {
        "flow" => { let raw: raw::RawFlowDiagram = toml::from_str(input)?; validate_flow(raw) }
        "tier" => { let raw: raw::RawTierDiagram = toml::from_str(input)?; validate_tier(raw) }
        "sequence" => Err(DeclartError::InvalidValue {
            field: "kind".to_string(),
            value: "sequence".to_string(),
            hint: "`sequence` was renamed to `flow` in v0.17 — update your diagram to `kind = \"flow\"`".to_string(),
        }),
        "hierarchy" => { let raw: raw::RawHierarchyDiagram = toml::from_str(input)?; validate_hierarchy(raw) }
        "matrix" => { let raw: raw::RawMatrixDiagram = toml::from_str(input)?; validate_matrix(raw) }
        "hub_spoke" => { let raw: raw::RawHubSpokeDiagram = toml::from_str(input)?; validate_hub_spoke(raw) }
        "venn" => { let raw: raw::RawVennDiagram = toml::from_str(input)?; validate_venn(raw) }
        "timeline" => { let raw: raw::RawTimelineDiagram = toml::from_str(input)?; validate_timeline(raw) }
        "comparison" => { let raw: raw::RawComparisonDiagram = toml::from_str(input).map_err(|e| keyed_cells(toml::from_str(input).ok(), e))?; validate_comparison(raw) }
        "state" => { let raw: raw::RawStateDiagram = toml::from_str(input)?; validate_state(raw) }
        "system" => { let raw: raw::RawSystemDiagram = toml::from_str(input)?; validate_system(raw) }
        "stack" => { let raw: raw::RawStackDiagram = toml::from_str(input)?; validate_stack(raw) }
        "fields" => { let raw: raw::RawFieldsDiagram = toml::from_str(input)?; validate_fields(raw) }
        other => Err(DeclartError::UnknownKind(other.to_string())),
    }
}

/// Every diagram kind the parser accepts, in documentation order.
///
/// Front ends (CLI hints, WASM `kinds()`) read this list instead of keeping their own copy.
pub const KINDS: &[&str] = &[
    "flow",
    "tier",
    "hierarchy",
    "timeline",
    "matrix",
    "hub_spoke",
    "venn",
    "comparison",
    "state",
    "system",
    "stack",
    "fields",
];

// ---- The rules the parser enforces, named so `schema` reads the same numbers -----------------

/// What `emphasis` takes. The parser looks values up here and the schema lists them from here, so
/// a value cannot be accepted without being listed.
pub(crate) const EMPHASES: &[(&str, Emphasis)] = &[
    ("primary", Emphasis::Primary),
    ("secondary", Emphasis::Secondary),
];
/// What `status` takes.
pub(crate) const STATUSES: &[(&str, Status)] = &[
    ("success", Status::Success),
    ("normal", Status::Normal),
    ("warning", Status::Warning),
    ("critical", Status::Critical),
];
/// Quadrant names, in slot order (top-left first).
pub(crate) const QUADRANT_POSITIONS: &[&str] =
    &["top-left", "top-right", "bottom-left", "bottom-right"];
/// What a state's `role` takes.
pub(crate) const STATE_ROLES: &[(&str, StateRole)] = &[
    ("initial", StateRole::Initial),
    ("terminal", StateRole::Terminal),
];
/// What a transition's `type` takes.
pub(crate) const TRANSITION_KINDS: &[(&str, TransitionKind)] = &[
    ("normal", TransitionKind::Normal),
    ("exception", TransitionKind::Exception),
];
/// What a system node's `role` takes.
pub(crate) const SYSTEM_ROLES: &[(&str, SystemRole)] = &[
    ("store", SystemRole::Store),
    ("external", SystemRole::External),
    ("actor", SystemRole::Actor),
];
/// What a system link's `direction` takes; the first is the default.
pub(crate) const LINK_DIRECTIONS: &[(&str, LinkDirection)] = &[
    ("forward", LinkDirection::Forward),
    ("both", LinkDirection::Both),
    ("none", LinkDirection::None),
];
/// What a system link's `relation` takes; the first is the default.
pub(crate) const LINK_RELATIONS: &[(&str, LinkRelation)] = &[
    ("direct", LinkRelation::Direct),
    ("indirect", LinkRelation::Indirect),
];

/// The value of `table` named `name`.
fn lookup<T: Clone>(table: &[(&str, T)], name: &str) -> Option<T> {
    table
        .iter()
        .find(|(n, _)| *n == name)
        .map(|(_, v)| v.clone())
}

/// The names `table` accepts, in order.
pub(crate) fn names<T>(table: &[(&'static str, T)]) -> Vec<&'static str> {
    table.iter().map(|(n, _)| *n).collect()
}

pub(crate) const FLOW_VIEWS: &[&str] = &["process", "cycle", "funnel", "swimlane"];
pub(crate) const TIER_VIEWS: &[&str] = &["pyramid", "concentric"];
pub(crate) const HIERARCHY_VIEWS: &[&str] = &["org_chart", "fishbone", "mind_map", "decision"];
pub(crate) const TIMELINE_VIEWS: &[&str] = &["calendar", "ordinal"];
pub(crate) const VENN_VIEWS: &[&str] = &["overlap", "tradeoff"];

pub(crate) const CYCLE_MIN_ITEMS: usize = 2;
pub(crate) const FUNNEL_MIN_ITEMS: usize = 2;
pub(crate) const FUNNEL_MAX_ITEMS: usize = 10;
pub(crate) const SWIMLANE_MIN_ACTORS: usize = 2;
pub(crate) const FISHBONE_MIN_CATEGORIES: usize = 2;
pub(crate) const FISHBONE_MAX_CATEGORIES: usize = 20;
/// A question and its two answers.
pub(crate) const DECISION_MIN_NODES: usize = 3;
pub(crate) const DECISION_MAX_NODES: usize = 20;
pub(crate) const MATRIX_QUADRANT_COUNT: usize = 4;
pub(crate) const MAX_ITEMS_PER_QUADRANT: usize = 6;
pub(crate) const VENN_MIN_SETS: usize = 2;
pub(crate) const VENN_MAX_SETS: usize = 3;
pub(crate) const TRADEOFF_SETS: usize = 3;
pub(crate) const FIELDS_MIN_FIELDS: usize = 2;
pub(crate) const FIELDS_MAX_FIELDS: usize = 24;
pub(crate) const FIELDS_MAX_ROWS: u64 = 16;
pub(crate) const TIMELINE_MIN_EVENTS: usize = 2;
pub(crate) const ORDINAL_MIN_DATES: usize = 2;
pub(crate) const HUB_SPOKE_MIN_SPOKES: usize = 2;
pub(crate) const STACK_MIN_STACKS: usize = 2;
pub(crate) const STACK_MAX_STACKS: usize = 3;
pub(crate) const STACK_MAX_LAYERS: usize = 8;
pub(crate) const STATE_MIN_STATES: usize = 2;
pub(crate) const COMPARISON_MAX_ROWS: usize = 20;
pub(crate) const COMPARISON_MAX_COLUMNS: usize = 16;

/// The views a kind accepts, in declaration order. Empty for a kind without a `view` field; `None`
/// for a kind that does not exist.
pub fn views(kind: &str) -> Option<&'static [&'static str]> {
    match kind {
        "flow" => Some(FLOW_VIEWS),
        "tier" => Some(TIER_VIEWS),
        "hierarchy" => Some(HIERARCHY_VIEWS),
        "timeline" => Some(TIMELINE_VIEWS),
        "venn" => Some(VENN_VIEWS),
        "matrix" | "hub_spoke" | "comparison" | "state" | "system" | "stack" | "fields" => {
            Some(&[])
        }
        _ => None,
    }
}

/// Checks `view` against the views of `kind`, returning the kind's views and the view when one was
/// given. An omitted view stays `None`: what that means differs per kind (and per caller).
pub(crate) fn checked_view<'a>(
    kind: &str,
    view: Option<&'a str>,
) -> Result<(&'static [&'static str], Option<&'a str>), DeclartError> {
    let known = views(kind).ok_or_else(|| DeclartError::UnknownKind(kind.to_string()))?;
    match view {
        Some(v) if !known.contains(&v) => {
            let hint = if known.is_empty() {
                format!("`{kind}` has no views")
            } else {
                format!("Valid views for `{kind}`: {}", known.join(", "))
            };
            Err(DeclartError::InvalidValue {
                field: "view".to_string(),
                value: v.to_string(),
                hint,
            })
        }
        _ => Ok((known, view)),
    }
}

pub fn parse_json(input: &str) -> Result<Diagram, DeclartError> {
    let probe: raw::KindProbe = serde_json::from_str(input)?;
    match probe.kind.as_str() {
        "flow" => { let raw: raw::RawFlowDiagram = serde_json::from_str(input)?; validate_flow(raw) }
        "tier" => { let raw: raw::RawTierDiagram = serde_json::from_str(input)?; validate_tier(raw) }
        "sequence" => Err(DeclartError::InvalidValue {
            field: "kind".to_string(),
            value: "sequence".to_string(),
            hint: "`sequence` was renamed to `flow` in v0.17 — update your diagram to `\"kind\": \"flow\"`".to_string(),
        }),
        "hierarchy" => { let raw: raw::RawHierarchyDiagram = serde_json::from_str(input)?; validate_hierarchy(raw) }
        "matrix" => { let raw: raw::RawMatrixDiagram = serde_json::from_str(input)?; validate_matrix(raw) }
        "hub_spoke" => { let raw: raw::RawHubSpokeDiagram = serde_json::from_str(input)?; validate_hub_spoke(raw) }
        "venn" => { let raw: raw::RawVennDiagram = serde_json::from_str(input)?; validate_venn(raw) }
        "timeline" => { let raw: raw::RawTimelineDiagram = serde_json::from_str(input)?; validate_timeline(raw) }
        "comparison" => { let raw: raw::RawComparisonDiagram = serde_json::from_str(input).map_err(|e| keyed_cells(serde_json::from_str(input).ok(), e))?; validate_comparison(raw) }
        "state" => { let raw: raw::RawStateDiagram = serde_json::from_str(input)?; validate_state(raw) }
        "system" => { let raw: raw::RawSystemDiagram = serde_json::from_str(input)?; validate_system(raw) }
        "stack" => { let raw: raw::RawStackDiagram = serde_json::from_str(input)?; validate_stack(raw) }
        "fields" => { let raw: raw::RawFieldsDiagram = serde_json::from_str(input)?; validate_fields(raw) }
        other => Err(DeclartError::UnknownKind(other.to_string())),
    }
}

/// Auto-detects input format and parses into a validated [`Diagram`].
///
/// If the trimmed input starts with `{`, JSON parsing is used; otherwise TOML.
pub fn parse_auto(input: &str) -> Result<Diagram, DeclartError> {
    if input.trim_start().starts_with('{') {
        parse_json(input)
    } else {
        parse(input)
    }
}

/// The declaration's `lang`: a BCP 47 tag whose primary subtag names a language the text
/// equivalent can be written in. Kept as written; an unsupported tag is an error rather
/// than a silent fall-back to English, which would put English under a page marked otherwise.
fn parse_lang(lang: Option<String>) -> Result<Option<String>, DeclartError> {
    let Some(tag) = lang else {
        return Ok(None);
    };
    if crate::describe::Lang::from_tag(&tag).is_none() {
        return Err(DeclartError::InvalidValue {
            field: "lang".to_string(),
            value: tag,
            hint: format!(
                "the text equivalent can be written in: {}",
                crate::describe::Lang::TAGS.join(", ")
            ),
        });
    }
    Ok(Some(tag.trim().to_string()))
}

fn parse_emphasis(s: Option<&str>) -> Result<Option<Emphasis>, DeclartError> {
    match s {
        None => Ok(None),
        Some(name) => lookup(EMPHASES, name)
            .map(Some)
            .ok_or_else(|| DeclartError::InvalidValue {
                field: "emphasis".to_string(),
                value: name.to_string(),
                hint: format!("Valid values are: {}", names(EMPHASES).join(", ")),
            }),
    }
}

fn parse_status(s: Option<&str>) -> Result<Option<Status>, DeclartError> {
    match s {
        None => Ok(None),
        Some(name) => lookup(STATUSES, name)
            .map(Some)
            .ok_or_else(|| DeclartError::InvalidValue {
                field: "status".to_string(),
                value: name.to_string(),
                hint: format!("Valid values are: {}", names(STATUSES).join(", ")),
            }),
    }
}

fn parse_items(raw_items: Vec<raw::RawItem>) -> Result<Vec<Item>, DeclartError> {
    raw_items
        .into_iter()
        .map(|item| {
            let emphasis = parse_emphasis(item.emphasis.as_deref())?;
            let status = parse_status(item.status.as_deref())?;
            Ok(Item {
                label: item.label,
                emphasis,
                status,
            })
        })
        .collect()
}

fn parse_flow_items(raw_items: Vec<raw::RawFlowItem>) -> Result<Vec<FlowItem>, DeclartError> {
    raw_items
        .into_iter()
        .map(|item| {
            let emphasis = parse_emphasis(item.emphasis.as_deref())?;
            let status = parse_status(item.status.as_deref())?;
            Ok(FlowItem {
                label: item.label,
                emphasis,
                status,
                actor: item.actor,
            })
        })
        .collect()
}

fn validate_flow(raw: raw::RawFlowDiagram) -> Result<Diagram, DeclartError> {
    debug_assert_eq!(raw.kind, "flow");
    if raw.items.is_empty() {
        return Err(DeclartError::EmptyItems);
    }
    let view = match raw.view.as_deref() {
        None | Some("process") => FlowView::Process,
        Some("cycle")     => FlowView::Cycle,
        Some("funnel")    => FlowView::Funnel,
        Some("swimlane")  => FlowView::Swimlane,
        Some("pyramid") => return Err(DeclartError::InvalidValue {
            field: "view".to_string(),
            value: "pyramid".to_string(),
            hint: "pyramid is now a separate kind: use `kind = \"tier\"` with `view = \"pyramid\"` (or omit `view`)".to_string(),
        }),
        Some(other) => return Err(DeclartError::InvalidValue {
            field: "view".to_string(),
            value: other.to_string(),
            hint: format!("Valid view values for flow: {}", FLOW_VIEWS.join(", ")),
        }),
    };
    let n = raw.items.len();
    match view {
        FlowView::Cycle if n < CYCLE_MIN_ITEMS => {
            return Err(DeclartError::TooFewItems {
                kind: "flow/cycle",
                min: CYCLE_MIN_ITEMS,
                got: n,
            })
        }
        FlowView::Funnel if n < FUNNEL_MIN_ITEMS => {
            return Err(DeclartError::TooFewItems {
                kind: "flow/funnel",
                min: FUNNEL_MIN_ITEMS,
                got: n,
            })
        }
        FlowView::Funnel if n > FUNNEL_MAX_ITEMS => {
            return Err(DeclartError::InvalidValue {
                field: "items".to_string(),
                value: format!("{n} items"),
                hint: format!("Funnel view supports at most {FUNNEL_MAX_ITEMS} stages."),
            })
        }
        FlowView::Swimlane => {
            // Every item must have a non-empty actor
            for item in &raw.items {
                if item.actor.as_ref().map(|a| a.is_empty()).unwrap_or(true) {
                    return Err(DeclartError::InvalidValue {
                        field: "actor".to_string(),
                        value: "(missing)".to_string(),
                        hint: "Every item must have a non-empty `actor` field when view = \"swimlane\"".to_string(),
                    });
                }
            }
            // Must have at least 2 distinct actors
            let distinct: std::collections::HashSet<&str> = raw
                .items
                .iter()
                .map(|i| i.actor.as_deref().unwrap_or(""))
                .collect();
            if distinct.len() < SWIMLANE_MIN_ACTORS {
                return Err(DeclartError::InvalidValue {
                    field: "actor".to_string(),
                    value: format!("{} distinct actor(s)", distinct.len()),
                    hint: format!(
                        "Swimlane view requires at least {SWIMLANE_MIN_ACTORS} distinct actor values"
                    ),
                });
            }
        }
        _ => {}
    }
    let items = parse_flow_items(raw.items)?;
    Ok(Diagram::Flow(FlowDiagram {
        title: raw.title,
        lang: parse_lang(raw.lang)?,
        view,
        items,
    }))
}

fn validate_tier(raw: raw::RawTierDiagram) -> Result<Diagram, DeclartError> {
    debug_assert_eq!(raw.kind, "tier");
    if raw.items.is_empty() {
        return Err(DeclartError::EmptyItems);
    }
    let view = match raw.view.as_deref() {
        None | Some("pyramid") => TierView::Pyramid,
        Some("concentric") => TierView::Concentric,
        Some(other) => {
            return Err(DeclartError::InvalidValue {
                field: "view".to_string(),
                value: other.to_string(),
                hint: format!("Valid view values for tier: {}", TIER_VIEWS.join(", ")),
            })
        }
    };
    let items = parse_items(raw.items)?;
    Ok(Diagram::Tier(TierDiagram {
        title: raw.title,
        lang: parse_lang(raw.lang)?,
        view,
        items,
    }))
}

fn validate_hierarchy(raw: raw::RawHierarchyDiagram) -> Result<Diagram, DeclartError> {
    debug_assert_eq!(raw.kind, "hierarchy");
    if raw.nodes.is_empty() {
        return Err(DeclartError::EmptyItems);
    }

    // Build identifier sets. Each node is identified by its id (if set) or label.
    let labels: std::collections::HashSet<&str> =
        raw.nodes.iter().map(|n| n.label.as_str()).collect();
    // Different paths of a decision may end in the same conclusion or ask the same question again.
    let decision = raw.view.as_deref() == Some("decision");
    if !decision && labels.len() != raw.nodes.len() {
        return Err(DeclartError::InvalidValue {
            field: "label".to_string(),
            value: "(duplicate)".to_string(),
            hint: "Each node label must be unique within the diagram".to_string(),
        });
    }

    let ids: std::collections::HashSet<&str> =
        raw.nodes.iter().filter_map(|n| n.id.as_deref()).collect();

    // Check for duplicate ids
    let id_count = raw.nodes.iter().filter(|n| n.id.is_some()).count();
    if ids.len() != id_count {
        return Err(DeclartError::InvalidValue {
            field: "id".to_string(),
            value: "(duplicate)".to_string(),
            hint: "Each node id must be unique within the diagram".to_string(),
        });
    }

    // Validate parent references: parent can match an id or a label
    for node in &raw.nodes {
        let node_key = node.id.as_deref().unwrap_or(&node.label);
        if let Some(parent) = &node.parent {
            if !ids.contains(parent.as_str()) && !labels.contains(parent.as_str()) {
                return Err(DeclartError::InvalidValue {
                    field: "parent".to_string(),
                    value: parent.clone(),
                    hint: "parent must reference an existing node id or label".to_string(),
                });
            }
            let same_label = raw.nodes.iter().filter(|n| n.label == *parent).count();
            if !ids.contains(parent.as_str()) && same_label > 1 {
                return Err(DeclartError::InvalidValue {
                    field: "parent".to_string(),
                    value: parent.clone(),
                    hint: format!(
                        "{same_label} nodes are labelled \"{parent}\". Give the one you mean an `id` and name that in `parent`"
                    ),
                });
            }
            let by_label = !ids.contains(parent.as_str()) || !decision;
            if node_key == parent.as_str() || (by_label && node.label == *parent) {
                return Err(DeclartError::InvalidValue {
                    field: "parent".to_string(),
                    value: parent.clone(),
                    hint: "A node cannot be its own parent".to_string(),
                });
            }
        }
    }

    let root_count = raw.nodes.iter().filter(|n| n.parent.is_none()).count();
    if root_count == 0 {
        return Err(DeclartError::InvalidValue {
            field: "parent".to_string(),
            value: "(all nodes have parents)".to_string(),
            hint: "At least one root node (with no parent) is required".to_string(),
        });
    }
    if root_count > 0 {
        // Every node must hang from a root: a ring of parents has no place in the tree.
        let parent_of = |i: usize| -> Option<usize> {
            let parent = raw.nodes[i].parent.as_deref()?;
            raw.nodes
                .iter()
                .position(|n| n.id.as_deref() == Some(parent))
                .or_else(|| raw.nodes.iter().position(|n| n.label == parent))
        };
        for i in 0..raw.nodes.len() {
            let above = std::iter::successors(Some(i), |&n| parent_of(n));
            if above.take(raw.nodes.len() + 1).count() > raw.nodes.len() {
                return Err(DeclartError::InvalidValue {
                    field: "parent".to_string(),
                    value: raw.nodes[i].parent.clone().unwrap_or_default(),
                    hint: format!(
                        "\"{}\" does not hang from a root: its parents lead back around. Remove the parent of one node in the ring",
                        raw.nodes[i].label
                    ),
                });
            }
        }
    }
    let view = match raw.view.as_deref() {
        None => {
            if root_count == 1 {
                HierarchyView::OrgChart
            } else {
                HierarchyView::Fishbone
            }
        }
        Some("org_chart") => HierarchyView::OrgChart,
        Some("fishbone") => HierarchyView::Fishbone,
        Some("mind_map") => HierarchyView::MindMap,
        Some("decision") => HierarchyView::Decision,
        Some(other) => {
            return Err(DeclartError::InvalidValue {
                field: "view".to_string(),
                value: other.to_string(),
                hint: format!(
                    "Valid view values for hierarchy: {}",
                    HIERARCHY_VIEWS.join(", ")
                ),
            })
        }
    };
    match view {
        HierarchyView::OrgChart | HierarchyView::MindMap if root_count != 1 => {
            return Err(DeclartError::InvalidValue {
                field: "parent".to_string(),
                value: format!("{root_count} root nodes"),
                hint: "org_chart and mind_map views require exactly one root node".to_string(),
            })
        }
        HierarchyView::Decision if root_count != 1 => {
            return Err(DeclartError::InvalidValue {
                field: "parent".to_string(),
                value: format!("{root_count} root nodes"),
                hint: "a decision starts from one question: exactly one node has no `parent`"
                    .to_string(),
            })
        }
        HierarchyView::Fishbone if root_count < FISHBONE_MIN_CATEGORIES => {
            return Err(DeclartError::TooFewItems {
                kind: "hierarchy/fishbone",
                min: FISHBONE_MIN_CATEGORIES,
                got: root_count,
            })
        }
        HierarchyView::Fishbone if root_count > FISHBONE_MAX_CATEGORIES => {
            return Err(DeclartError::InvalidValue {
                field: "nodes".to_string(),
                value: format!("{root_count} root nodes"),
                hint: format!(
                    "fishbone view supports at most {FISHBONE_MAX_CATEGORIES} cause categories"
                ),
            })
        }
        _ => {}
    }
    if view == HierarchyView::Fishbone {
        let is_category = |n: &raw::RawHierarchyNode, parent: &str| {
            n.parent.is_none() && (n.id.as_deref() == Some(parent) || n.label == parent)
        };
        for node in &raw.nodes {
            let Some(parent) = &node.parent else { continue };
            if !raw.nodes.iter().any(|n| is_category(n, parent)) {
                return Err(DeclartError::InvalidValue {
                    field: "parent".to_string(),
                    value: parent.clone(),
                    hint: format!(
                        "the fishbone view has two levels, so the parent of \"{}\" must be a cause category (a node with no parent). Use the org_chart or mind_map view for a deeper tree",
                        node.label
                    ),
                });
            }
        }
    }

    let nodes = raw
        .nodes
        .into_iter()
        .map(|n| HierarchyNode {
            label: n.label,
            id: n.id,
            parent: n.parent,
            answer: n.answer,
        })
        .collect();
    let diagram = HierarchyDiagram {
        title: raw.title,
        lang: parse_lang(raw.lang)?,
        effect: raw.effect,
        view,
        nodes,
    };
    check_answers(&diagram)?;
    Ok(Diagram::Hierarchy(diagram))
}

/// The `answer` of every node: in the `decision` view all but the root have one and the answers to
/// one question differ; no other view takes them.
fn check_answers(d: &HierarchyDiagram) -> Result<(), DeclartError> {
    let invalid = |value: &str, hint: String| {
        Err(DeclartError::InvalidValue {
            field: "answer".to_string(),
            value: value.to_string(),
            hint,
        })
    };
    if d.view != HierarchyView::Decision {
        return match d.nodes.iter().find_map(|n| n.answer.as_deref()) {
            Some(answer) => invalid(
                answer,
                "`answer` belongs to the decision view. Add `view = \"decision\"`, or remove it"
                    .to_string(),
            ),
            None => Ok(()),
        };
    }
    if d.nodes.len() < DECISION_MIN_NODES {
        return Err(DeclartError::TooFewItems {
            kind: "hierarchy/decision",
            min: DECISION_MIN_NODES,
            got: d.nodes.len(),
        });
    }
    if d.nodes.len() > DECISION_MAX_NODES {
        return Err(DeclartError::InvalidValue {
            field: "nodes".to_string(),
            value: format!("{} nodes", d.nodes.len()),
            hint: format!(
                "the decision view takes at most {DECISION_MAX_NODES} nodes. Draw a branch as a diagram of its own"
            ),
        });
    }

    let children = d.children();
    let Some(root) = d.nodes.iter().position(|n| n.parent.is_none()) else {
        return Ok(());
    };
    if let Some(answer) = &d.nodes[root].answer {
        return invalid(
            answer,
            format!(
                "\"{}\" is the first question, so no answer leads to it. Remove its `answer`",
                d.nodes[root].label
            ),
        );
    }
    // From the root down, so every node can be pointed at by the answers that lead to it — labels
    // may repeat, the answers to one question may not.
    let mut open = std::collections::VecDeque::from([(root, String::new())]);
    while let Some((question, path)) = open.pop_front() {
        let place = if path.is_empty() {
            format!("the first question, \"{}\"", d.nodes[question].label)
        } else {
            format!("\"{}\" (at {path})", d.nodes[question].label)
        };
        let mut seen: Vec<&str> = Vec::new();
        for &child in &children[question] {
            let answer = d.nodes[child].answer.as_deref().unwrap_or("");
            if answer.trim().is_empty() {
                return invalid(
                    answer,
                    format!(
                        "\"{}\" needs an `answer`: the answer to {place} that leads to it",
                        d.nodes[child].label
                    ),
                );
            }
            if seen.contains(&answer) {
                return invalid(
                    answer,
                    format!("two nodes have this answer to {place}. Each answer leads to one node"),
                );
            }
            seen.push(answer);
            let below = if path.is_empty() {
                answer.to_string()
            } else {
                format!("{path} › {answer}")
            };
            open.push_back((child, below));
        }
        if let [only] = seen[..] {
            return invalid(
                only,
                format!("this is the only answer to {place}. A question needs two or more: add what the other answers lead to"),
            );
        }
    }
    Ok(())
}

fn validate_matrix(raw: raw::RawMatrixDiagram) -> Result<Diagram, DeclartError> {
    debug_assert_eq!(raw.kind, "matrix");
    if raw.quadrants.len() != MATRIX_QUADRANT_COUNT {
        return Err(DeclartError::InvalidQuadrantCount(raw.quadrants.len()));
    }

    let has_positions = raw.quadrants.iter().any(|q| q.position.is_some());

    let quadrants = if has_positions {
        // position-based: all four must declare a distinct position
        let mut slots: [Option<Item>; 4] = [None, None, None, None];
        for q in raw.quadrants {
            let pos = q.position.ok_or_else(|| DeclartError::InvalidValue {
                field: "position".to_string(),
                value: "(missing)".to_string(),
                hint: format!(
                    "When any quadrant has position, all must specify it. Valid: {}",
                    QUADRANT_POSITIONS.join(", ")
                ),
            })?;
            let slot = match QUADRANT_POSITIONS.iter().position(|p| *p == pos.as_str()) {
                Some(slot) => slot,
                None => {
                    return Err(DeclartError::InvalidValue {
                        field: "position".to_string(),
                        value: pos,
                        hint: format!("Valid values: {}", QUADRANT_POSITIONS.join(", ")),
                    })
                }
            };
            if slots[slot].is_some() {
                return Err(DeclartError::InvalidValue {
                    field: "position".to_string(),
                    value: pos,
                    hint: "Duplicate quadrant position".to_string(),
                });
            }
            slots[slot] = Some(Item {
                label: q.label,
                emphasis: parse_emphasis(q.emphasis.as_deref())?,
                status: parse_status(q.status.as_deref())?,
            });
        }
        slots.into_iter().map(|s| s.unwrap()).collect::<Vec<Item>>()
    } else {
        // index order (backward compatible)
        raw.quadrants
            .into_iter()
            .map(|q| -> Result<Item, DeclartError> {
                Ok(Item {
                    label: q.label,
                    emphasis: parse_emphasis(q.emphasis.as_deref())?,
                    status: parse_status(q.status.as_deref())?,
                })
            })
            .collect::<Result<Vec<Item>, DeclartError>>()?
    };

    // Parse optional items classified into quadrants.
    let mut per_quadrant = [0usize; 4];
    let mut items = Vec::with_capacity(raw.items.len());
    for raw_item in raw.items {
        let slot = position_slot(&raw_item.quadrant)?;
        per_quadrant[slot] += 1;
        if per_quadrant[slot] > MAX_ITEMS_PER_QUADRANT {
            return Err(DeclartError::InvalidValue {
                field: "items".to_string(),
                value: format!("{} items in one quadrant", per_quadrant[slot]),
                hint: format!(
                    "A matrix quadrant supports at most {MAX_ITEMS_PER_QUADRANT} items for legibility"
                ),
            });
        }
        items.push(crate::model::MatrixItem {
            label: raw_item.label,
            emphasis: parse_emphasis(raw_item.emphasis.as_deref())?,
            status: parse_status(raw_item.status.as_deref())?,
            quadrant: slot,
        });
    }

    Ok(Diagram::Matrix(MatrixDiagram {
        title: raw.title,
        lang: parse_lang(raw.lang)?,
        x_axis: raw.x_axis,
        y_axis: raw.y_axis,
        x_low: raw.x_low,
        x_high: raw.x_high,
        y_low: raw.y_low,
        y_high: raw.y_high,
        quadrants,
        items,
    }))
}

/// Maps a quadrant position name to its slot index 0–3 ([TL, TR, BL, BR]).
fn position_slot(pos: &str) -> Result<usize, DeclartError> {
    QUADRANT_POSITIONS
        .iter()
        .position(|p| *p == pos)
        .ok_or_else(|| DeclartError::InvalidValue {
            field: "quadrant".to_string(),
            value: pos.to_string(),
            hint: format!("Valid values: {}", QUADRANT_POSITIONS.join(", ")),
        })
}

fn validate_venn(raw: raw::RawVennDiagram) -> Result<Diagram, DeclartError> {
    debug_assert_eq!(raw.kind, "venn");
    let n = raw.sets.len();
    if !(VENN_MIN_SETS..=VENN_MAX_SETS).contains(&n) {
        return Err(DeclartError::InvalidValue {
            field: "sets".to_string(),
            value: format!("{} sets", n),
            hint: format!("Venn diagrams require exactly {VENN_MIN_SETS} or {VENN_MAX_SETS} sets"),
        });
    }
    let (_, view) = checked_view("venn", raw.view.as_deref())?;
    let view = match view {
        Some("tradeoff") => VennView::Tradeoff,
        _ => VennView::Overlap,
    };
    if view == VennView::Tradeoff && n != TRADEOFF_SETS {
        return Err(DeclartError::InvalidValue {
            field: "sets".to_string(),
            value: format!("{n} sets"),
            hint: format!("the tradeoff view takes exactly {TRADEOFF_SETS} sets: any two can be had together, never all three"),
        });
    }
    check_intersections(&raw, view)?;
    let sets = raw
        .sets
        .into_iter()
        .map(|s| VennSet { label: s.label })
        .collect();
    let intersections = raw
        .intersections
        .into_iter()
        .map(|i| VennIntersection {
            sets: i.sets,
            label: i.label,
        })
        .collect();
    Ok(Diagram::Venn(VennDiagram {
        title: raw.title,
        lang: parse_lang(raw.lang)?,
        view,
        sets,
        intersections,
    }))
}

/// Every intersection names a region of the picture, and no two name the same one.
fn check_intersections(raw: &raw::RawVennDiagram, view: VennView) -> Result<(), DeclartError> {
    let invalid = |field: &str, value: String, hint: String| {
        Err(DeclartError::InvalidValue {
            field: field.to_string(),
            value,
            hint,
        })
    };
    let names: Vec<&str> = raw.sets.iter().map(|s| s.label.as_str()).collect();
    if let Some(i) = (1..names.len()).find(|&i| names[..i].contains(&names[i])) {
        return invalid(
            "label",
            names[i].to_string(),
            "two sets have this label, and an intersection names its sets by label".to_string(),
        );
    }
    let mut regions: Vec<Vec<usize>> = Vec::new();
    for intersection in &raw.intersections {
        let label = &intersection.label;
        let mut region = Vec::new();
        for set in &intersection.sets {
            match names.iter().position(|n| n == set) {
                Some(i) => region.push(i),
                None => {
                    return invalid(
                        "sets",
                        set.clone(),
                        format!(
                            "the intersection \"{label}\" names a set that is not declared. The sets are: {}",
                            names.join(", ")
                        ),
                    )
                }
            }
        }
        region.sort_unstable();
        region.dedup();
        let named = intersection.sets.join(", ");
        if region.len() < 2 || region.len() != intersection.sets.len() {
            return invalid(
                "sets",
                named,
                format!("the intersection \"{label}\" must name two or more different sets"),
            );
        }
        if view == VennView::Tradeoff && region.len() != 2 {
            return invalid(
                "sets",
                named,
                format!("in the tradeoff view all three cannot be had together, so \"{label}\" must name two sets. Where they can, use the overlap view"),
            );
        }
        if regions.contains(&region) {
            return invalid(
                "sets",
                named,
                format!("\"{label}\" is the second intersection of these sets. Put both texts in one label"),
            );
        }
        regions.push(region);
    }
    Ok(())
}

fn validate_timeline(raw: raw::RawTimelineDiagram) -> Result<Diagram, DeclartError> {
    debug_assert_eq!(raw.kind, "timeline");
    if raw.events.len() < TIMELINE_MIN_EVENTS {
        return Err(DeclartError::TooFewItems {
            kind: "timeline",
            min: TIMELINE_MIN_EVENTS,
            got: raw.events.len(),
        });
    }
    let (_, view) = checked_view("timeline", raw.view.as_deref())?;
    let view = match view {
        Some("ordinal") => TimelineView::Ordinal,
        _ => TimelineView::Calendar,
    };
    let events = raw
        .events
        .into_iter()
        .map(timeline_event)
        .collect::<Result<Vec<_>, _>>()?;
    // Where each event begins: a day, or a place in the declared order.
    let starts = match view {
        TimelineView::Calendar => events
            .iter()
            .map(|e| calendar_start(&e.when))
            .collect::<Result<Vec<_>, _>>()?,
        TimelineView::Ordinal => ordinal_starts(&events)?,
    };
    let mut events: Vec<(i64, TimelineEvent)> = starts.into_iter().zip(events).collect();
    events.sort_by_key(|(start, _)| *start);
    let events = events.into_iter().map(|(_, event)| event).collect();
    Ok(Diagram::Timeline(TimelineDiagram {
        title: raw.title,
        lang: parse_lang(raw.lang)?,
        view,
        events,
    }))
}

/// One event with its shape checked: a `date`, or a `start` and an `end`.
fn timeline_event(e: raw::RawTimelineEvent) -> Result<TimelineEvent, DeclartError> {
    const SHAPE_HINT: &str =
        "Each event needs either `date` (a milestone) or both `start` and `end` (a period)";
    let raw::RawTimelineEvent {
        date,
        start,
        end,
        label,
        emphasis,
        status,
    } = e;
    let shape_error = |problem: &str| DeclartError::InvalidValue {
        field: "events".to_string(),
        value: format!("{label}: {problem}"),
        hint: SHAPE_HINT.to_string(),
    };
    let when = match (date, start, end) {
        (Some(date), None, None) => TimelineWhen::Point(date),
        (None, Some(start), Some(end)) => TimelineWhen::Span { start, end },
        (Some(_), _, _) => return Err(shape_error("`date` combined with `start`/`end`")),
        (None, None, None) => return Err(shape_error("no date given")),
        (None, _, _) => return Err(shape_error("`start` and `end` must be given together")),
    };
    Ok(TimelineEvent {
        when,
        label,
        emphasis: parse_emphasis(emphasis.as_deref())?,
        status: parse_status(status.as_deref())?,
    })
}

/// The day an event of the `calendar` view begins, its dates checked.
fn calendar_start(when: &TimelineWhen) -> Result<i64, DeclartError> {
    let parse_date = |field: &str, value: &str| {
        PartialDate::parse(value).ok_or_else(|| DeclartError::InvalidValue {
            field: field.to_string(),
            value: value.to_string(),
            hint: "Date must be a valid YYYY, YYYY-MM, or YYYY-MM-DD. For a sequence without calendar dates use `view = \"ordinal\"`".to_string(),
        })
    };
    Ok(match when {
        TimelineWhen::Point(date) => parse_date("date", date)?.start_day(),
        TimelineWhen::Span { start, end } => {
            let s = parse_date("start", start)?;
            if parse_date("end", end)?.end_day_exclusive() <= s.start_day() {
                return Err(DeclartError::InvalidValue {
                    field: "end".to_string(),
                    value: end.clone(),
                    hint: format!("`end` must not be before `start` ({start})"),
                });
            }
            s.start_day()
        }
    })
}

/// The place in the order each event of the `ordinal` view begins at. The order is the one the
/// `date`s are declared in; a period may be declared anywhere.
fn ordinal_starts(events: &[TimelineEvent]) -> Result<Vec<i64>, DeclartError> {
    let invalid = |field: &str, value: &str, hint: String| DeclartError::InvalidValue {
        field: field.to_string(),
        value: value.to_string(),
        hint,
    };
    let mut names: Vec<&str> = Vec::new();
    for event in events {
        if let TimelineWhen::Point(name) = &event.when {
            if names.contains(&name.as_str()) {
                return Err(invalid(
                    "date",
                    name,
                    "In the `ordinal` view a `date` is the name a period refers to, so each one is used once".to_string(),
                ));
            }
            names.push(name);
        }
    }
    if names.len() < ORDINAL_MIN_DATES {
        return Err(invalid(
            "events",
            &format!("{} with a `date`", names.len()),
            format!("The `ordinal` view orders the events that have a `date`; give at least {ORDINAL_MIN_DATES}"),
        ));
    }
    let place = |field: &str, name: &str| {
        names.iter().position(|n| *n == name).ok_or_else(|| {
            invalid(
                field,
                name,
                format!(
                    "Not the `date` of any event here. The dates are: {}",
                    names.join(", ")
                ),
            )
        })
    };
    events
        .iter()
        .map(|event| match &event.when {
            TimelineWhen::Point(name) => Ok(place("date", name)? as i64),
            TimelineWhen::Span { start, end } => {
                let from = place("start", start)?;
                if place("end", end)? < from {
                    return Err(invalid(
                        "end",
                        end,
                        format!("`end` must not be before `start` ({start})"),
                    ));
                }
                Ok(from as i64)
            }
        })
        .collect()
}

fn validate_hub_spoke(raw: raw::RawHubSpokeDiagram) -> Result<Diagram, DeclartError> {
    debug_assert_eq!(raw.kind, "hub_spoke");
    if raw.spokes.len() < HUB_SPOKE_MIN_SPOKES {
        return Err(DeclartError::TooFewItems {
            kind: "hub_spoke",
            min: HUB_SPOKE_MIN_SPOKES,
            got: raw.spokes.len(),
        });
    }
    let spokes = parse_items(raw.spokes)?;
    Ok(Diagram::HubSpoke(HubSpokeDiagram {
        title: raw.title,
        lang: parse_lang(raw.lang)?,
        center: raw.center,
        spokes,
    }))
}

fn validate_fields(raw: raw::RawFieldsDiagram) -> Result<Diagram, DeclartError> {
    debug_assert_eq!(raw.kind, "fields");
    let invalid = |field: &str, value: String, hint: String| DeclartError::InvalidValue {
        field: field.to_string(),
        value,
        hint,
    };
    let count = raw.fields.len();
    if count < FIELDS_MIN_FIELDS {
        return Err(DeclartError::TooFewItems {
            kind: "fields",
            min: FIELDS_MIN_FIELDS,
            got: count,
        });
    }
    if count > FIELDS_MAX_FIELDS {
        return Err(invalid(
            "fields",
            format!("{count} fields"),
            format!("a diagram takes at most {FIELDS_MAX_FIELDS} fields. Draw a part of them as a diagram of its own"),
        ));
    }
    let positive = |field: &str, n: i64, what: &str| match u64::try_from(n) {
        Ok(n) if n > 0 => Ok(n),
        _ => Err(invalid(
            field,
            n.to_string(),
            format!("{what} must be 1 or more"),
        )),
    };
    let word = raw
        .word
        .map(|n| positive("word", n, "the length of a row"))
        .transpose()?;
    let fields = raw
        .fields
        .into_iter()
        .map(|f| {
            let length = f
                .length
                .map(|n| positive("length", n, &format!("the length of \"{}\"", f.label)))
                .transpose()?;
            Ok(FieldsPart {
                length,
                emphasis: parse_emphasis(f.emphasis.as_deref())?,
                label: f.label,
            })
        })
        .collect::<Result<Vec<_>, DeclartError>>()?;

    let with_length = fields.iter().any(|f| f.length.is_some());
    if with_length {
        if let Some(f) = fields[..count - 1].iter().find(|f| f.length.is_none()) {
            return Err(invalid(
                "length",
                "(none)".to_string(),
                format!("\"{}\" has no length and other fields do. Only the last field may have an open length", f.label),
            ));
        }
    }
    if let Some(word) = word {
        if !with_length {
            return Err(invalid(
                "word",
                word.to_string(),
                "`word` is the length of a row, so the fields need a `length`".to_string(),
            ));
        }
        if let Err(problem) = field_rows(&fields, word) {
            // A row of half the length, or a third …, that everything fits.
            let shorter = (2..=8)
                .filter(|d| word % d == 0)
                .map(|d| word / d)
                .find(|w| field_rows(&fields, *w).is_ok());
            let hint = match shorter {
                Some(shorter) => format!("{problem}. The fields fit `word = {shorter}`, or leave `word` out for a single row"),
                None => format!("{problem}. Correct the lengths, or leave `word` out for a single row"),
            };
            return Err(invalid("word", word.to_string(), hint));
        }
    }
    Ok(Diagram::Fields(FieldsDiagram {
        title: raw.title,
        lang: parse_lang(raw.lang)?,
        word,
        fields,
    }))
}

/// Checks that the fields fill rows of `word`: each ends inside its row or fills whole rows, and no
/// row is left short. The error says which row is off and by how much.
fn field_rows(fields: &[FieldsPart], word: u64) -> Result<(), String> {
    // The row being filled, counted from 0, and how much of it is taken.
    let (mut row, mut used) = (0_u64, 0_u64);
    let short = |row: u64, used: u64| {
        Err(format!(
            "row {} holds {used} of {word}, {} short",
            row + 1,
            word - used
        ))
    };
    for f in fields {
        match f.length {
            // An open length takes a row of its own.
            None if used > 0 => return short(row, used),
            None => row += 1,
            Some(length) if used == 0 && length >= word => {
                if length % word != 0 {
                    return Err(format!(
                        "\"{}\" starts row {} and is {length} long, which leaves {} in its last row of {word}",
                        f.label,
                        row + 1,
                        length % word
                    ));
                }
                row = row.saturating_add(length / word);
            }
            Some(length) if length > word - used => {
                return Err(format!(
                    "\"{}\" runs over the end of row {} by {}",
                    f.label,
                    row + 1,
                    length - (word - used)
                ));
            }
            Some(length) => {
                used += length;
                if used == word {
                    (row, used) = (row + 1, 0);
                }
            }
        }
        if row > FIELDS_MAX_ROWS || (row == FIELDS_MAX_ROWS && used > 0) {
            return Err(format!("that makes more than {FIELDS_MAX_ROWS} rows"));
        }
    }
    if used > 0 {
        return short(row, used);
    }
    Ok(())
}

fn validate_stack(raw: raw::RawStackDiagram) -> Result<Diagram, DeclartError> {
    debug_assert_eq!(raw.kind, "stack");
    let invalid = |field: &str, value: String, hint: String| DeclartError::InvalidValue {
        field: field.to_string(),
        value,
        hint,
    };
    let n = raw.stacks.len();
    if !(STACK_MIN_STACKS..=STACK_MAX_STACKS).contains(&n) {
        return Err(invalid(
            "stacks",
            format!("{n} stacks"),
            format!("A `stack` diagram compares {STACK_MIN_STACKS} or {STACK_MAX_STACKS} stacks. For a single one use `kind = \"tier\"`"),
        ));
    }
    let names: Vec<String> = raw.stacks.into_iter().map(|s| s.label).collect();
    if let Some(name) = repeated(&names) {
        return Err(invalid(
            "stacks",
            name.clone(),
            "Stack labels must be unique: a layer names its stack by label".to_string(),
        ));
    }

    let mut by_stack: Vec<Vec<raw::RawStackLayer>> = names.iter().map(|_| Vec::new()).collect();
    for layer in raw.layers {
        let Some(i) = names.iter().position(|s| *s == layer.stack) else {
            return Err(invalid(
                "stack",
                layer.stack,
                format!("Not a declared stack. The stacks are: {}", names.join(", ")),
            ));
        };
        by_stack[i].push(layer);
    }
    for (name, layers) in names.iter().zip(&by_stack) {
        if layers.is_empty() || layers.len() > STACK_MAX_LAYERS {
            return Err(invalid(
                "layers",
                format!("{} in stack `{name}`", layers.len()),
                format!("Every stack has 1 to {STACK_MAX_LAYERS} layers"),
            ));
        }
    }

    let first: Vec<String> = by_stack[0].iter().map(|l| l.label.clone()).collect();
    if let Some(label) = repeated(&first) {
        return Err(invalid(
            "layers",
            label.clone(),
            "The layers of the first stack have unique labels: `covers` names them".to_string(),
        ));
    }
    let stacks = names
        .into_iter()
        .zip(by_stack)
        .enumerate()
        .map(|(i, (label, layers))| {
            Ok(Stack {
                layers: stack_layers(&label, layers, &first, i == 0)?,
                label,
            })
        })
        .collect::<Result<Vec<_>, DeclartError>>()?;
    Ok(Diagram::Stack(StackDiagram {
        title: raw.title,
        lang: parse_lang(raw.lang)?,
        stacks,
    }))
}

/// The first of `names` that also stands earlier in the list.
fn repeated(names: &[String]) -> Option<&String> {
    (names.iter().enumerate())
        .find(|(i, name)| names[..*i].contains(name))
        .map(|(_, name)| name)
}

/// The layers of one stack, their `covers` resolved to positions in the `first` stack.
fn stack_layers(
    stack: &str,
    layers: Vec<raw::RawStackLayer>,
    first: &[String],
    is_first: bool,
) -> Result<Vec<StackLayer>, DeclartError> {
    let error = |layer: &str, value: String, hint: String| DeclartError::InvalidValue {
        field: format!("covers of layer `{layer}`"),
        value,
        hint,
    };
    let any = layers.iter().any(|l| l.covers.is_some());
    let mut free_from = 0;
    layers
        .into_iter()
        .map(|layer| {
            let emphasis = parse_emphasis(layer.emphasis.as_deref())?;
            let covers = match layer.covers {
                None if any && !is_first => {
                    return Err(error(
                        &layer.label,
                        "none".to_string(),
                        format!("When one layer of a stack has `covers`, all of them do; only some in `{stack}` have it"),
                    ))
                }
                None => None,
                Some(_) if is_first => {
                    return Err(error(
                        &layer.label,
                        "a list".to_string(),
                        "`covers` names layers of the first stack, so the first stack itself has none".to_string(),
                    ))
                }
                Some(names) => {
                    let mut at = names
                        .iter()
                        .map(|name| {
                            first.iter().position(|l| l == name).ok_or_else(|| {
                                error(
                                    &layer.label,
                                    name.clone(),
                                    format!("Not a layer of the first stack. Its layers are: {}", first.join(", ")),
                                )
                            })
                        })
                        .collect::<Result<Vec<_>, _>>()?;
                    at.sort_unstable();
                    let Some(start) = at
                        .first()
                        .copied()
                        .filter(|_| at.windows(2).all(|w| w[1] == w[0] + 1))
                    else {
                        return Err(error(
                            &layer.label,
                            names.join(", "),
                            "`covers` lists one or more layers that follow one another in the first stack, each once".to_string(),
                        ));
                    };
                    if start < free_from {
                        return Err(error(
                            &layer.label,
                            names.join(", "),
                            format!("The layers of `{stack}` are listed from top to bottom, so what each one covers lies below what the one before it covers"),
                        ));
                    }
                    free_from = start + at.len();
                    Some(start..free_from)
                }
            };
            Ok(StackLayer {
                label: layer.label,
                emphasis,
                covers,
            })
        })
        .collect()
}

/// The error for a comparison that does not read: how to change it when its rows name their cells by
/// column (the shape before `cells`), the parser's own message otherwise.
fn keyed_cells<E: Into<DeclartError>>(old: Option<raw::KeyedComparison>, error: E) -> DeclartError {
    let found = old.and_then(|d| {
        let labels: Vec<String> = d.columns.into_iter().map(|c| c.label).collect();
        let key = d.rows.iter().flat_map(|r| r.keys()).find(|k| {
            labels.contains(k) && !matches!(k.as_str(), "label" | "emphasis" | "cells")
        })?;
        Some((key.clone(), labels))
    });
    match found {
        Some((key, labels)) => DeclartError::InvalidValue {
            field: "rows".to_string(),
            value: key,
            hint: format!(
                "A row lists its cells in the order of the columns, not by column name — write `cells = [...]` with one text for each of: {} (\"\" for an empty cell)",
                labels.join(", ")
            ),
        },
        None => error.into(),
    }
}

fn validate_comparison(raw: raw::RawComparisonDiagram) -> Result<Diagram, DeclartError> {
    debug_assert_eq!(raw.kind, "comparison");
    if raw.rows.is_empty() {
        return Err(DeclartError::InvalidValue {
            field: "rows".to_string(),
            value: "0 rows".to_string(),
            hint: "Comparison tables require at least 1 row".to_string(),
        });
    }
    if raw.columns.is_empty() {
        return Err(DeclartError::InvalidValue {
            field: "columns".to_string(),
            value: "0 columns".to_string(),
            hint: "Comparison tables require at least 1 column".to_string(),
        });
    }
    if raw.rows.len() > COMPARISON_MAX_ROWS {
        return Err(DeclartError::InvalidValue {
            field: "rows".to_string(),
            value: format!("{} rows", raw.rows.len()),
            hint: format!(
                "Comparison tables support at most {COMPARISON_MAX_ROWS} rows for legibility"
            ),
        });
    }
    if raw.columns.len() > COMPARISON_MAX_COLUMNS {
        return Err(DeclartError::InvalidValue {
            field: "columns".to_string(),
            value: format!("{} columns", raw.columns.len()),
            hint: format!(
                "Comparison tables support at most {COMPARISON_MAX_COLUMNS} columns for legibility"
            ),
        });
    }

    let columns = raw
        .columns
        .into_iter()
        .map(|c| {
            Ok(ComparisonColumn {
                label: c.label,
                emphasis: parse_emphasis(c.emphasis.as_deref())?,
            })
        })
        .collect::<Result<Vec<_>, DeclartError>>()?;
    let rows = raw
        .rows
        .into_iter()
        .map(|r| {
            // A missing cell is not read as an empty one: the cells after it would all be one
            // column off, and the table would still look right.
            if r.cells.len() != columns.len() {
                let labels: Vec<&str> = columns.iter().map(|c| c.label.as_str()).collect();
                return Err(DeclartError::InvalidValue {
                    field: format!("cells of row `{}`", r.label),
                    value: format!("{} cells", r.cells.len()),
                    hint: format!(
                        "Write one cell for each of the {} columns, in this order: {} (\"\" for an empty cell)",
                        columns.len(),
                        labels.join(", ")
                    ),
                });
            }
            Ok(ComparisonRow {
                label: r.label,
                emphasis: parse_emphasis(r.emphasis.as_deref())?,
                cells: r.cells,
            })
        })
        .collect::<Result<Vec<_>, DeclartError>>()?;

    Ok(Diagram::Comparison(ComparisonDiagram {
        title: raw.title,
        lang: parse_lang(raw.lang)?,
        columns,
        rows,
    }))
}

fn validate_state(raw: raw::RawStateDiagram) -> Result<Diagram, DeclartError> {
    debug_assert_eq!(raw.kind, "state");

    if raw.states.len() < STATE_MIN_STATES {
        return Err(DeclartError::TooFewItems {
            kind: "state",
            min: STATE_MIN_STATES,
            got: raw.states.len(),
        });
    }

    // Duplicate label check
    let labels: std::collections::HashSet<&str> =
        raw.states.iter().map(|s| s.label.as_str()).collect();
    if labels.len() != raw.states.len() {
        return Err(DeclartError::InvalidValue {
            field: "label".to_string(),
            value: "(duplicate)".to_string(),
            hint: "Each state label must be unique; use `id` to disambiguate if labels collide"
                .to_string(),
        });
    }

    // Duplicate id check
    let ids: Vec<&str> = raw.states.iter().filter_map(|s| s.id.as_deref()).collect();
    let id_set: std::collections::HashSet<&str> = ids.iter().copied().collect();
    if id_set.len() != ids.len() {
        return Err(DeclartError::InvalidValue {
            field: "id".to_string(),
            value: "(duplicate)".to_string(),
            hint: "Each state id must be unique within the diagram".to_string(),
        });
    }

    // Parse roles and enforce at-most-one initial
    let mut initial_count = 0_usize;
    let mut states = Vec::with_capacity(raw.states.len());
    for s in raw.states {
        let role = match s.role.as_deref() {
            None => None,
            Some(name) => match lookup(STATE_ROLES, name) {
                Some(role) => {
                    if role == StateRole::Initial {
                        initial_count += 1;
                    }
                    Some(role)
                }
                None => {
                    return Err(DeclartError::InvalidValue {
                        field: "role".to_string(),
                        value: name.to_string(),
                        hint: format!("Valid values: {}", names(STATE_ROLES).join(", ")),
                    })
                }
            },
        };
        states.push(StateNode {
            label: s.label,
            id: s.id,
            role,
        });
    }
    if initial_count > 1 {
        return Err(DeclartError::InvalidValue {
            field: "role".to_string(),
            value: format!("{initial_count} initial states"),
            hint: "At most one state may have role = \"initial\"".to_string(),
        });
    }

    // Build reachable key set (id OR label for each state)
    let reachable: std::collections::HashSet<&str> = states
        .iter()
        .flat_map(|s| {
            let mut keys = vec![s.label.as_str()];
            if let Some(id) = s.id.as_deref() {
                keys.push(id);
            }
            keys
        })
        .collect();

    // Parse transitions
    let mut transitions = Vec::with_capacity(raw.transitions.len());
    for t in raw.transitions {
        if !reachable.contains(t.from.as_str()) {
            return Err(DeclartError::InvalidValue {
                field: "from".to_string(),
                value: t.from.clone(),
                hint: "from must reference an existing state id or label".to_string(),
            });
        }
        if !reachable.contains(t.to.as_str()) {
            return Err(DeclartError::InvalidValue {
                field: "to".to_string(),
                value: t.to.clone(),
                hint: "to must reference an existing state id or label".to_string(),
            });
        }
        let kind = match t.kind.as_deref() {
            None => TransitionKind::Normal,
            Some(name) => match lookup(TRANSITION_KINDS, name) {
                Some(kind) => kind,
                None => {
                    return Err(DeclartError::InvalidValue {
                        field: "type".to_string(),
                        value: name.to_string(),
                        hint: format!("Valid values: {}", names(TRANSITION_KINDS).join(", ")),
                    })
                }
            },
        };
        transitions.push(StateTransition {
            from: t.from,
            to: t.to,
            trigger: t.trigger,
            kind,
        });
    }

    Ok(Diagram::State(StateDiagram {
        title: raw.title,
        lang: parse_lang(raw.lang)?,
        states,
        transitions,
    }))
}

/// Most nodes, groups and links one system diagram holds — past this a diagram stops being
/// readable at a glance, and splitting it is the better drawing.
pub(crate) const SYSTEM_MIN_NODES: usize = 2;
pub(crate) const SYSTEM_MAX_NODES: usize = 16;
pub(crate) const SYSTEM_MAX_GROUPS: usize = 6;
pub(crate) const SYSTEM_MAX_LINKS: usize = 24;

fn invalid(field: &str, value: impl Into<String>, hint: impl Into<String>) -> DeclartError {
    DeclartError::InvalidValue {
        field: field.to_string(),
        value: value.into(),
        hint: hint.into(),
    }
}

fn validate_system(raw: raw::RawSystemDiagram) -> Result<Diagram, DeclartError> {
    debug_assert_eq!(raw.kind, "system");
    use std::collections::{HashMap, HashSet};

    if raw.nodes.len() < SYSTEM_MIN_NODES {
        return Err(DeclartError::TooFewItems {
            kind: "system",
            min: SYSTEM_MIN_NODES,
            got: raw.nodes.len(),
        });
    }
    for (what, got, max) in [
        ("nodes", raw.nodes.len(), SYSTEM_MAX_NODES),
        ("groups", raw.groups.len(), SYSTEM_MAX_GROUPS),
        ("links", raw.links.len(), SYSTEM_MAX_LINKS),
    ] {
        if got > max {
            return Err(invalid(
                what,
                got.to_string(),
                format!("A system diagram holds at most {max} {what}; split it into two diagrams, one per concern"),
            ));
        }
    }

    // One namespace for nodes and groups, so a link can name either.
    let mut seen: HashSet<&str> = HashSet::new();
    for id in raw
        .groups
        .iter()
        .map(|g| g.id.as_str())
        .chain(raw.nodes.iter().map(|n| n.id.as_str()))
    {
        if !seen.insert(id) {
            return Err(invalid(
                "id",
                id,
                "Each node and group id must be unique within the diagram",
            ));
        }
    }

    let group_parent: HashMap<&str, Option<&str>> = raw
        .groups
        .iter()
        .map(|g| (g.id.as_str(), g.parent.as_deref()))
        .collect();
    for g in &raw.groups {
        if let Some(p) = g.parent.as_deref() {
            if p == g.id {
                return Err(invalid("parent", p, "A group cannot sit inside itself"));
            }
            let Some(grand) = group_parent.get(p) else {
                return Err(invalid(
                    "parent",
                    p,
                    "parent must be the id of another group",
                ));
            };
            if grand.is_some() {
                return Err(invalid(
                    "parent",
                    p,
                    "Groups nest at most two deep (a group inside a group)",
                ));
            }
        }
    }
    for n in &raw.nodes {
        if let Some(g) = n.group.as_deref() {
            if !group_parent.contains_key(g) {
                return Err(invalid("group", g, "group must be the id of a group"));
            }
        }
    }

    // A link's end is a node or a group; the groups above it decide what it may reach.
    let node_group: HashMap<&str, Option<&str>> = raw
        .nodes
        .iter()
        .map(|n| (n.id.as_str(), n.group.as_deref()))
        .collect();
    let chain_of = |id: &str| -> Vec<String> {
        let mut chain = vec![id.to_string()];
        let mut at = node_group
            .get(id)
            .copied()
            .or_else(|| group_parent.get(id).copied())
            .flatten();
        while let Some(g) = at {
            chain.push(g.to_string());
            at = group_parent.get(g).copied().flatten();
        }
        chain
    };
    let mut links = Vec::with_capacity(raw.links.len());
    for l in raw.links {
        for end in [&l.from, &l.to] {
            if !seen.contains(end.as_str()) {
                return Err(invalid(
                    "link",
                    end.clone(),
                    "from and to must be the id of a node or group",
                ));
            }
        }
        if l.from == l.to {
            return Err(invalid(
                "link",
                l.from,
                "A link joins two different ends; a state that loops back is a `state` diagram",
            ));
        }
        if chain_of(&l.from).contains(&l.to) || chain_of(&l.to).contains(&l.from) {
            return Err(invalid(
                "link",
                format!("{} → {}", l.from, l.to),
                "A link cannot join a group to something inside it",
            ));
        }
        let direction = match l.direction.as_deref() {
            None => LINK_DIRECTIONS[0].1.clone(),
            Some(name) => lookup(LINK_DIRECTIONS, name).ok_or_else(|| {
                invalid(
                    "direction",
                    name,
                    format!("Valid values are: {}", names(LINK_DIRECTIONS).join(", ")),
                )
            })?,
        };
        let relation = match l.relation.as_deref() {
            None => LINK_RELATIONS[0].1.clone(),
            Some(name) => lookup(LINK_RELATIONS, name).ok_or_else(|| {
                invalid(
                    "relation",
                    name,
                    format!("Valid values are: {}", names(LINK_RELATIONS).join(", ")),
                )
            })?,
        };
        links.push(SystemLink {
            from: l.from,
            to: l.to,
            label: l.label,
            direction,
            relation,
        });
    }

    let mut nodes = Vec::with_capacity(raw.nodes.len());
    for n in raw.nodes {
        let role = match n.role.as_deref() {
            None => None,
            Some(name) => Some(lookup(SYSTEM_ROLES, name).ok_or_else(|| {
                invalid(
                    "role",
                    name,
                    format!("Valid values are: {}", names(SYSTEM_ROLES).join(", ")),
                )
            })?),
        };
        nodes.push(SystemNode {
            id: n.id,
            label: n.label,
            group: n.group,
            role,
            emphasis: parse_emphasis(n.emphasis.as_deref())?,
            status: parse_status(n.status.as_deref())?,
        });
    }

    Ok(Diagram::System(SystemDiagram {
        title: raw.title,
        lang: parse_lang(raw.lang)?,
        groups: raw
            .groups
            .into_iter()
            .map(|g| SystemGroup {
                id: g.id,
                label: g.label,
                parent: g.parent,
            })
            .collect(),
        nodes,
        links,
    }))
}

#[cfg(test)]
mod tests {
    use super::{parse, parse_auto, parse_json, KINDS};
    use crate::error::DeclartError;
    use crate::model::{Diagram, FlowView, HierarchyView, StateRole, TierView, TimelineWhen};

    // --- flow tests ---

    #[test]
    fn parse_flow_defaults_to_process_view() {
        let input = "kind = \"flow\"\n\n[[items]]\nlabel = \"Plan\"\n\n[[items]]\nlabel = \"Do\"\n";
        let diagram = parse(input).unwrap();
        let Diagram::Flow(d) = diagram else {
            panic!("expected Flow")
        };
        assert_eq!(d.view, FlowView::Process);
        assert_eq!(d.items.len(), 2);
    }

    #[test]
    fn parse_hierarchy_rejects_a_ring_of_parents() {
        let input = "kind = \"hierarchy\"
[[nodes]]
label = \"R\"
[[nodes]]
label = \"A\"
parent = \"B\"
[[nodes]]
label = \"B\"
parent = \"A\"
";
        for view in ["org_chart", "mind_map"] {
            let input = format!("view = \"{view}\"\n{input}");
            let error = parse(&input).unwrap_err().to_string();
            assert!(error.contains("does not hang from a root"), "{error}");
        }
    }

    #[test]
    fn parse_fishbone_rejects_a_third_level() {
        let input = "kind = \"hierarchy\"
view = \"fishbone\"
[[nodes]]
label = \"A\"
[[nodes]]
label = \"B\"
[[nodes]]
label = \"C\"
parent = \"A\"
";
        assert!(parse(input).is_ok());
        let deeper = format!(
            "{input}[[nodes]]
label = \"D\"
parent = \"C\"
"
        );
        let error = parse(&deeper).unwrap_err().to_string();
        assert!(error.contains("two levels"), "{error}");
    }

    #[test]
    fn parse_flow_explicit_view_cycle() {
        let input = "kind = \"flow\"\nview = \"cycle\"\n\n[[items]]\nlabel = \"A\"\n\n[[items]]\nlabel = \"B\"\n";
        let diagram = parse(input).unwrap();
        let Diagram::Flow(d) = diagram else { panic!() };
        assert_eq!(d.view, FlowView::Cycle);
    }

    #[test]
    fn parse_flow_explicit_view_funnel() {
        let input = "kind = \"flow\"\nview = \"funnel\"\n\n[[items]]\nlabel = \"A\"\n\n[[items]]\nlabel = \"B\"\n";
        let diagram = parse(input).unwrap();
        let Diagram::Flow(d) = diagram else { panic!() };
        assert_eq!(d.view, FlowView::Funnel);
    }

    #[test]
    fn parse_flow_pyramid_view_gives_migration_hint() {
        let input = "kind = \"flow\"\nview = \"pyramid\"\n\n[[items]]\nlabel = \"Top\"\n";
        let err = parse(input).unwrap_err();
        assert!(
            err.to_string().contains("tier"),
            "error should mention tier kind"
        );
    }

    #[test]
    fn parse_tier_defaults_to_pyramid_view() {
        let input =
            "kind = \"tier\"\n\n[[items]]\nlabel = \"Top\"\n\n[[items]]\nlabel = \"Bottom\"\n";
        let diagram = parse(input).unwrap();
        let Diagram::Tier(d) = diagram else {
            panic!("expected Tier")
        };
        assert_eq!(d.view, TierView::Pyramid);
        assert_eq!(d.items.len(), 2);
    }

    #[test]
    fn parse_tier_explicit_view_pyramid() {
        let input = "kind = \"tier\"\nview = \"pyramid\"\n\n[[items]]\nlabel = \"A\"\n";
        let diagram = parse(input).unwrap();
        let Diagram::Tier(d) = diagram else { panic!() };
        assert_eq!(d.view, TierView::Pyramid);
    }

    #[test]
    fn parse_tier_explicit_view_concentric() {
        let input = "kind = \"tier\"\nview = \"concentric\"\n\n[[items]]\nlabel = \"Core\"\n\n[[items]]\nlabel = \"Outer\"\n";
        let diagram = parse(input).unwrap();
        let Diagram::Tier(d) = diagram else {
            panic!("expected Tier")
        };
        assert_eq!(d.view, TierView::Concentric);
        assert_eq!(d.items.len(), 2);
    }

    #[test]
    fn parse_tier_rejects_invalid_view() {
        let input = "kind = \"tier\"\nview = \"cycle\"\n\n[[items]]\nlabel = \"A\"\n";
        let err = parse(input).unwrap_err();
        // Hint should mention both supported views so the migration path is clear.
        assert!(
            format!("{err}").contains("concentric"),
            "invalid-view hint should list concentric"
        );
    }

    #[test]
    fn parse_flow_rejects_invalid_view() {
        let input = "kind = \"flow\"\nview = \"unknown\"\n\n[[items]]\nlabel = \"A\"\n";
        assert!(parse(input).is_err());
    }

    #[test]
    fn parse_flow_cycle_requires_two_items() {
        let input = "kind = \"flow\"\nview = \"cycle\"\n\n[[items]]\nlabel = \"Only\"\n";
        assert!(parse(input).is_err());
    }

    #[test]
    fn parse_flow_funnel_requires_two_items() {
        let input = "kind = \"flow\"\nview = \"funnel\"\n\n[[items]]\nlabel = \"Only\"\n";
        assert!(parse(input).is_err());
    }

    #[test]
    fn parse_sequence_gives_deprecation_hint() {
        let input = "kind = \"sequence\"\n\n[[items]]\nlabel = \"A\"\n";
        let err = parse(input).unwrap_err();
        assert!(
            err.to_string().contains("renamed to `flow`"),
            "error should mention renamed to flow"
        );
    }

    #[test]
    fn parse_rejects_old_flow_kind_names() {
        for kind in &["process", "cycle", "funnel", "pyramid"] {
            let input = format!("kind = \"{kind}\"\n\n[[items]]\nlabel = \"A\"\n");
            assert!(parse(&input).is_err(), "kind '{kind}' should be rejected");
        }
    }

    #[test]
    fn parse_flow_item_status_values() {
        use crate::model::Status;
        let input = r#"
kind = "flow"

[[items]]
label = "Build"
status = "success"

[[items]]
label = "Deploy"
status = "critical"

[[items]]
label = "Review"
status = "warning"

[[items]]
label = "Idle"
status = "normal"

[[items]]
label = "Untracked"
"#;
        let diagram = parse(input).unwrap();
        let Diagram::Flow(d) = diagram else {
            panic!("expected Flow")
        };
        assert_eq!(d.items[0].status, Some(Status::Success));
        assert_eq!(d.items[1].status, Some(Status::Critical));
        assert_eq!(d.items[2].status, Some(Status::Warning));
        assert_eq!(d.items[3].status, Some(Status::Normal));
        assert_eq!(d.items[4].status, None);
    }

    #[test]
    fn parse_flow_status_orthogonal_to_emphasis() {
        use crate::model::{Emphasis, Status};
        let input = r#"
kind = "flow"

[[items]]
label = "Critical Path"
emphasis = "primary"
status = "critical"

[[items]]
label = "Other"
"#;
        let diagram = parse(input).unwrap();
        let Diagram::Flow(d) = diagram else { panic!() };
        assert_eq!(d.items[0].emphasis, Some(Emphasis::Primary));
        assert_eq!(d.items[0].status, Some(Status::Critical));
    }

    #[test]
    fn parse_flow_rejects_invalid_status() {
        let input = "kind = \"flow\"\n\n[[items]]\nlabel = \"A\"\nstatus = \"green\"\n\n[[items]]\nlabel = \"B\"\n";
        let err = parse(input).unwrap_err();
        assert!(
            err.to_string().contains("status"),
            "error should mention status"
        );
    }

    #[test]
    fn parse_tier_item_status() {
        use crate::model::Status;
        let input = "kind = \"tier\"\n\n[[items]]\nlabel = \"Top\"\nstatus = \"critical\"\n\n[[items]]\nlabel = \"Base\"\n";
        let diagram = parse(input).unwrap();
        let Diagram::Tier(d) = diagram else {
            panic!("expected Tier")
        };
        assert_eq!(d.items[0].status, Some(Status::Critical));
        assert_eq!(d.items[1].status, None);
    }

    #[test]
    fn parse_hub_spoke_spoke_status() {
        use crate::model::Status;
        let input = "kind = \"hub_spoke\"\ncenter = \"Core\"\n\n[[spokes]]\nlabel = \"Auth\"\nstatus = \"warning\"\n\n[[spokes]]\nlabel = \"DB\"\nstatus = \"success\"\n";
        let diagram = parse(input).unwrap();
        let Diagram::HubSpoke(d) = diagram else {
            panic!("expected HubSpoke")
        };
        assert_eq!(d.spokes[0].status, Some(Status::Warning));
        assert_eq!(d.spokes[1].status, Some(Status::Success));
    }

    #[test]
    fn parse_matrix_quadrant_status() {
        use crate::model::Status;
        let input = r#"
kind = "matrix"
x_axis = "Likelihood"
y_axis = "Impact"

[[quadrants]]
label = "Critical Risk"
position = "top-right"
status = "critical"

[[quadrants]]
label = "Monitor"
position = "top-left"

[[quadrants]]
label = "Low"
position = "bottom-left"
status = "success"

[[quadrants]]
label = "Watch"
position = "bottom-right"
status = "warning"
"#;
        let diagram = parse(input).unwrap();
        let Diagram::Matrix(d) = diagram else {
            panic!("expected Matrix")
        };
        // position reorders to [top-left, top-right, bottom-left, bottom-right]
        assert_eq!(d.quadrants[0].status, None); // Monitor (top-left)
        assert_eq!(d.quadrants[1].status, Some(Status::Critical)); // Critical Risk (top-right)
        assert_eq!(d.quadrants[2].status, Some(Status::Success)); // Low (bottom-left)
        assert_eq!(d.quadrants[3].status, Some(Status::Warning)); // Watch (bottom-right)
    }

    #[test]
    fn parse_tier_rejects_invalid_status() {
        let input = "kind = \"tier\"\n\n[[items]]\nlabel = \"Top\"\nstatus = \"bogus\"\n";
        assert!(
            parse(input).is_err(),
            "invalid status value should be rejected"
        );
    }

    #[test]
    fn parse_flow_swimlane_basic() {
        let input = r#"
kind = "flow"
view = "swimlane"

[[items]]
actor = "A"
label = "Step 1"

[[items]]
actor = "B"
label = "Step 2"
"#;
        let diagram = parse(input).unwrap();
        let Diagram::Flow(d) = diagram else {
            panic!("expected Flow")
        };
        assert_eq!(d.view, FlowView::Swimlane);
        assert_eq!(d.items[0].actor.as_deref(), Some("A"));
        assert_eq!(d.items[1].actor.as_deref(), Some("B"));
    }

    #[test]
    fn parse_flow_swimlane_rejects_missing_actor() {
        let input = r#"
kind = "flow"
view = "swimlane"
[[items]]
actor = "A"
label = "First"
[[items]]
label = "No actor"
"#;
        assert!(parse(input).is_err());
    }

    #[test]
    fn parse_flow_swimlane_rejects_single_actor() {
        let input = r#"
kind = "flow"
view = "swimlane"
[[items]]
actor = "A"
label = "Step 1"
[[items]]
actor = "A"
label = "Step 2"
"#;
        assert!(parse(input).is_err());
    }

    #[test]
    fn parse_flow_swimlane_hint_in_valid_view_error() {
        let input = "kind = \"flow\"\nview = \"unknown\"\n\n[[items]]\nlabel = \"A\"\n";
        let err = parse(input).unwrap_err();
        assert!(
            err.to_string().contains("swimlane"),
            "error hint should list swimlane"
        );
    }

    // --- hierarchy tests ---

    #[test]
    fn parse_hierarchy_auto_selects_org_chart_for_single_root() {
        let input = "kind = \"hierarchy\"\n\n[[nodes]]\nlabel = \"CEO\"\n\n[[nodes]]\nlabel = \"CTO\"\nparent = \"CEO\"\n";
        let diagram = parse(input).unwrap();
        let Diagram::Hierarchy(d) = diagram else {
            panic!()
        };
        assert_eq!(d.view, HierarchyView::OrgChart);
        assert_eq!(d.nodes.len(), 2);
    }

    #[test]
    fn parse_hierarchy_auto_selects_fishbone_for_multiple_roots() {
        let input = "kind = \"hierarchy\"\ntitle = \"Issues\"\n\n[[nodes]]\nlabel = \"Materials\"\n\n[[nodes]]\nlabel = \"Methods\"\n\n[[nodes]]\nlabel = \"Bad input\"\nparent = \"Materials\"\n";
        let diagram = parse(input).unwrap();
        let Diagram::Hierarchy(d) = diagram else {
            panic!()
        };
        assert_eq!(d.view, HierarchyView::Fishbone);
    }

    #[test]
    fn parse_hierarchy_explicit_view_org_chart() {
        let input = "kind = \"hierarchy\"\nview = \"org_chart\"\n\n[[nodes]]\nlabel = \"Root\"\n\n[[nodes]]\nlabel = \"Child\"\nparent = \"Root\"\n";
        let diagram = parse(input).unwrap();
        let Diagram::Hierarchy(d) = diagram else {
            panic!()
        };
        assert_eq!(d.view, HierarchyView::OrgChart);
    }

    #[test]
    fn parse_hierarchy_explicit_view_fishbone() {
        let input = "kind = \"hierarchy\"\nview = \"fishbone\"\ntitle = \"Effect\"\n\n[[nodes]]\nlabel = \"Cause A\"\n\n[[nodes]]\nlabel = \"Cause B\"\n";
        let diagram = parse(input).unwrap();
        let Diagram::Hierarchy(d) = diagram else {
            panic!()
        };
        assert_eq!(d.view, HierarchyView::Fishbone);
    }

    #[test]
    fn parse_hierarchy_org_chart_rejects_multiple_roots() {
        let input = "kind = \"hierarchy\"\nview = \"org_chart\"\n\n[[nodes]]\nlabel = \"Root A\"\n\n[[nodes]]\nlabel = \"Root B\"\n";
        assert!(parse(input).is_err());
    }

    #[test]
    fn parse_hierarchy_fishbone_requires_two_root_nodes() {
        let input = "kind = \"hierarchy\"\nview = \"fishbone\"\ntitle = \"Effect\"\n\n[[nodes]]\nlabel = \"Only Cause\"\n";
        assert!(parse(input).is_err());
    }

    #[test]
    fn parse_rejects_old_hierarchy_kind_names() {
        let org = "kind = \"org_chart\"\n\n[[nodes]]\nlabel = \"Root\"\n";
        assert!(parse(org).is_err());
        let fish = "kind = \"fishbone\"\neffect = \"E\"\n\n[[causes]]\nlabel = \"C1\"\n\n[[causes]]\nlabel = \"C2\"\n";
        assert!(parse(fish).is_err());
    }

    #[test]
    fn parse_hierarchy_node_id_allows_parent_by_id() {
        let input = r#"
kind = "hierarchy"

[[nodes]]
id = "ceo"
label = "Chief Executive Officer"

[[nodes]]
label = "CTO"
parent = "ceo"
"#;
        let diagram = parse(input).unwrap();
        let Diagram::Hierarchy(d) = diagram else {
            panic!()
        };
        assert_eq!(d.nodes.len(), 2);
        assert_eq!(d.nodes[0].id.as_deref(), Some("ceo"));
        assert_eq!(d.nodes[1].parent.as_deref(), Some("ceo"));
    }

    #[test]
    fn parse_hierarchy_rejects_duplicate_id() {
        let input = r#"
kind = "hierarchy"

[[nodes]]
id = "dup"
label = "Node A"

[[nodes]]
id = "dup"
label = "Node B"
"#;
        assert!(parse(input).is_err(), "duplicate id should be rejected");
    }

    #[test]
    fn parse_hierarchy_label_parent_still_works_without_id() {
        let input = "kind = \"hierarchy\"\n\n[[nodes]]\nlabel = \"CEO\"\n\n[[nodes]]\nlabel = \"CTO\"\nparent = \"CEO\"\n";
        assert!(
            parse(input).is_ok(),
            "existing label-based parent reference must still work"
        );
    }

    fn fields(word: Option<i64>, lengths: &[Option<i64>]) -> Result<Diagram, DeclartError> {
        let fields: Vec<_> = lengths
            .iter()
            .enumerate()
            .map(|(i, n)| serde_json::json!({ "label": format!("f{i}"), "length": n }))
            .collect();
        parse_json(
            &serde_json::json!({ "kind": "fields", "word": word, "fields": fields }).to_string(),
        )
    }

    #[test]
    fn parse_fields_accepts_the_layouts_the_spec_describes() {
        let all = |lengths: &[i64]| lengths.iter().map(|n| Some(*n)).collect::<Vec<_>>();
        fields(None, &[None; 7]).unwrap();
        fields(None, &all(&[1, 11, 52])).unwrap();
        fields(Some(32), &all(&[4, 8, 20, 16, 8, 8, 128, 128])).unwrap();
        fields(Some(16), &all(&[48, 48, 16])).unwrap();
        let mut tcp = all(&[16, 16, 32, 32, 4, 6, 6, 16, 16, 16]);
        tcp.push(None);
        fields(Some(32), &tcp).unwrap();
        fields(Some(i64::MAX), &all(&[i64::MAX, i64::MAX])).unwrap();
    }

    #[test]
    fn parse_fields_says_which_row_is_off_and_by_how_much() {
        for (word, lengths, expected) in [
            (32, vec![Some(16), Some(8)], "row 1 holds 24 of 32, 8 short"),
            (
                32,
                vec![Some(32), Some(20), Some(16)],
                "\"f2\" runs over the end of row 2 by 4",
            ),
            (32, vec![Some(48), Some(16)], "`word = 16`"),
            (32, vec![Some(16), None], "row 1 holds 16 of 32, 16 short"),
            (8, vec![Some(8), Some(128)], "more than 16 rows"),
            (1, vec![Some(i64::MAX), Some(i64::MAX)], "more than 16 rows"),
        ] {
            let message = fields(Some(word), &lengths).unwrap_err().to_string();
            assert!(message.contains(expected), "{lengths:?}: {message}");
        }
    }

    fn decision(nodes: &[(&str, Option<&str>, Option<&str>)]) -> Result<Diagram, DeclartError> {
        let nodes: Vec<_> = nodes
            .iter()
            .map(|(label, parent, answer)| {
                serde_json::json!({ "label": label, "parent": parent, "answer": answer })
            })
            .collect();
        parse_json(
            &serde_json::json!({ "kind": "hierarchy", "view": "decision", "nodes": nodes })
                .to_string(),
        )
    }

    #[test]
    fn parse_decision_points_at_a_node_by_the_answers_that_lead_to_it() {
        let message = decision(&[
            ("A?", None, None),
            ("B?", Some("A?"), Some("yes")),
            ("End", Some("A?"), Some("no")),
            ("C?", Some("B?"), Some("no")),
            ("End", Some("B?"), Some("yes")),
            ("End", Some("C?"), Some("yes")),
        ])
        .unwrap_err()
        .to_string();
        assert!(message.contains("yes › no"), "{message}");
        assert!(message.contains("two or more"), "{message}");
    }

    #[test]
    fn parse_decision_asks_for_an_id_when_a_parent_label_repeats() {
        let message = decision(&[
            ("A?", None, None),
            ("B?", Some("A?"), Some("yes")),
            ("B?", Some("A?"), Some("no")),
            ("End", Some("B?"), Some("yes")),
        ])
        .unwrap_err()
        .to_string();
        assert!(message.contains("`id`"), "{message}");
    }

    #[test]
    fn parse_decision_takes_at_most_twenty_nodes() {
        let answers: Vec<String> = (0..20).map(|i| format!("a{i}")).collect();
        let mut nodes = vec![("A?", None, None)];
        nodes.extend(
            answers
                .iter()
                .map(|a| ("End", Some("A?"), Some(a.as_str()))),
        );
        assert!(decision(&nodes[..20]).is_ok());
        assert!(decision(&nodes).unwrap_err().to_string().contains("20"));
    }

    #[test]
    fn parse_answer_outside_the_decision_view_is_an_error() {
        let message = parse("kind = \"hierarchy\"\n[[nodes]]\nlabel = \"CEO\"\n[[nodes]]\nlabel = \"CTO\"\nparent = \"CEO\"\nanswer = \"yes\"").unwrap_err().to_string();
        assert!(message.contains("decision"), "{message}");
    }

    #[test]
    fn parse_hierarchy_effect_field_separate_from_title() {
        let input = r#"
kind = "hierarchy"
view = "fishbone"
title = "API Performance"
effect = "Slow API Response"

[[nodes]]
label = "Materials"

[[nodes]]
label = "Methods"
"#;
        let diagram = parse(input).unwrap();
        let Diagram::Hierarchy(d) = diagram else {
            panic!()
        };
        assert_eq!(d.title.as_deref(), Some("API Performance"));
        assert_eq!(d.effect.as_deref(), Some("Slow API Response"));
    }

    #[test]
    fn parse_hierarchy_effect_defaults_to_none() {
        let input = "kind = \"hierarchy\"\nview = \"fishbone\"\ntitle = \"Issues\"\n\n[[nodes]]\nlabel = \"Materials\"\n\n[[nodes]]\nlabel = \"Methods\"\n";
        let diagram = parse(input).unwrap();
        let Diagram::Hierarchy(d) = diagram else {
            panic!()
        };
        assert!(d.effect.is_none());
    }

    // --- smoke tests for unchanged kinds ---

    #[test]
    fn parse_matrix_smoke() {
        let input = "kind = \"matrix\"\nx_axis = \"X\"\ny_axis = \"Y\"\n\n[[quadrants]]\nlabel = \"Q1\"\n\n[[quadrants]]\nlabel = \"Q2\"\n\n[[quadrants]]\nlabel = \"Q3\"\n\n[[quadrants]]\nlabel = \"Q4\"\n";
        assert!(parse(input).is_ok());
    }

    #[test]
    fn parse_matrix_axis_ends_are_optional_and_kept() {
        let quadrants = "
[[quadrants]]
label = \"Q1\"

[[quadrants]]
label = \"Q2\"

[[quadrants]]
label = \"Q3\"

[[quadrants]]
label = \"Q4\"
";
        let named = format!(
            "kind = \"matrix\"
x_axis = \"X\"
y_axis = \"Y\"
x_low = \"낮음\"
y_high = \"위\"
{quadrants}"
        );
        let Diagram::Matrix(m) = parse(&named).expect("parses") else {
            panic!("a matrix");
        };
        assert_eq!(m.x_low.as_deref(), Some("낮음"));
        assert_eq!(m.y_high.as_deref(), Some("위"));
        assert!(m.x_high.is_none() && m.y_low.is_none());

        let json = r#"{"kind":"matrix","x_axis":"X","y_axis":"Y","x_high":"High","quadrants":[{"label":"1"},{"label":"2"},{"label":"3"},{"label":"4"}]}"#;
        let Diagram::Matrix(m) = parse_json(json).expect("parses") else {
            panic!("a matrix");
        };
        assert_eq!(m.x_high.as_deref(), Some("High"));
    }

    #[test]
    fn every_listed_kind_is_dispatched() {
        for kind in KINDS {
            let err = parse(&format!(
                "kind = \"{kind}\"
"
            ))
            .err();
            assert!(
                !matches!(err, Some(DeclartError::UnknownKind(_))),
                "`{kind}` is in KINDS but not dispatched by parse"
            );
            let err = parse_json(&format!("{{\"kind\":\"{kind}\"}}")).err();
            assert!(
                !matches!(err, Some(DeclartError::UnknownKind(_))),
                "`{kind}` is in KINDS but not dispatched by parse_json"
            );
        }
    }

    #[test]
    fn parse_timeline_smoke() {
        let input = "kind = \"timeline\"\n\n[[events]]\ndate = \"2024\"\nlabel = \"A\"\n\n[[events]]\ndate = \"2025\"\nlabel = \"B\"\n";
        assert!(parse(input).is_ok());
    }

    #[test]
    fn parse_auto_dispatches_json_flow() {
        let input = r#"{"kind":"flow","view":"cycle","items":[{"label":"A"},{"label":"B"}]}"#;
        let diagram = parse_auto(input).unwrap();
        let Diagram::Flow(d) = diagram else { panic!() };
        assert_eq!(d.view, FlowView::Cycle);
    }

    #[test]
    fn parse_json_hierarchy() {
        let input =
            r#"{"kind":"hierarchy","nodes":[{"label":"CEO"},{"label":"CTO","parent":"CEO"}]}"#;
        let diagram = parse_json(input).unwrap();
        assert!(matches!(diagram, Diagram::Hierarchy(_)));
    }

    // --- existing tests preserved (matrix) ---

    #[test]
    fn parse_matrix_requires_four_quadrants() {
        let input = r#"
kind = "matrix"
x_axis = "Effort"
y_axis = "Impact"

[[quadrants]]
label = "Q1"

[[quadrants]]
label = "Q2"
"#;
        assert!(parse(input).is_err());
    }

    #[test]
    fn parse_matrix_with_position_reorders_quadrants() {
        let input = r#"
kind = "matrix"
x_axis = "X"
y_axis = "Y"

[[quadrants]]
label = "Bottom-Right"
position = "bottom-right"

[[quadrants]]
label = "Top-Left"
position = "top-left"

[[quadrants]]
label = "Top-Right"
position = "top-right"

[[quadrants]]
label = "Bottom-Left"
position = "bottom-left"
"#;
        let diagram = parse(input).unwrap();
        let Diagram::Matrix(d) = diagram else {
            panic!("expected Matrix")
        };
        assert_eq!(d.quadrants[0].label, "Top-Left");
        assert_eq!(d.quadrants[1].label, "Top-Right");
        assert_eq!(d.quadrants[2].label, "Bottom-Left");
        assert_eq!(d.quadrants[3].label, "Bottom-Right");
    }

    #[test]
    fn parse_matrix_position_rejects_duplicate() {
        let input = r#"
kind = "matrix"
x_axis = "X"
y_axis = "Y"

[[quadrants]]
label = "A"
position = "top-left"

[[quadrants]]
label = "B"
position = "top-left"

[[quadrants]]
label = "C"
position = "top-right"

[[quadrants]]
label = "D"
position = "bottom-left"
"#;
        assert!(
            parse(input).is_err(),
            "duplicate position should be rejected"
        );
    }

    #[test]
    fn parse_matrix_position_rejects_missing_on_some() {
        let input = r#"
kind = "matrix"
x_axis = "X"
y_axis = "Y"

[[quadrants]]
label = "A"
position = "top-left"

[[quadrants]]
label = "B"

[[quadrants]]
label = "C"
position = "top-right"

[[quadrants]]
label = "D"
position = "bottom-left"
"#;
        assert!(
            parse(input).is_err(),
            "mixed position/no-position should be rejected"
        );
    }

    #[test]
    fn parse_matrix_items_placed_into_quadrants() {
        use crate::model::Status;
        let input = r#"
kind = "matrix"
x_axis = "Market Share"
y_axis = "Growth"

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
quadrant = "top-right"
emphasis = "primary"

[[items]]
label = "Product C"
quadrant = "bottom-left"
status = "critical"
"#;
        let diagram = parse(input).unwrap();
        let Diagram::Matrix(d) = diagram else {
            panic!("expected Matrix")
        };
        assert_eq!(d.items.len(), 3);
        // top-right = slot 1, bottom-left = slot 2
        assert_eq!(d.items[0].quadrant, 1);
        assert_eq!(d.items[0].status, Some(Status::Success));
        assert_eq!(d.items[2].quadrant, 2);
        assert_eq!(d.items[2].status, Some(Status::Critical));
    }

    #[test]
    fn parse_matrix_item_rejects_bad_quadrant() {
        let input = r#"
kind = "matrix"
x_axis = "X"
y_axis = "Y"

[[quadrants]]
label = "A"
[[quadrants]]
label = "B"
[[quadrants]]
label = "C"
[[quadrants]]
label = "D"

[[items]]
label = "X"
quadrant = "middle"
"#;
        assert!(
            parse(input).is_err(),
            "invalid quadrant position should be rejected"
        );
    }

    #[test]
    fn parse_matrix_item_requires_quadrant_field() {
        // An item without `quadrant` is rejected (deny_unknown_fields + required field).
        let input = r#"
kind = "matrix"
x_axis = "X"
y_axis = "Y"

[[quadrants]]
label = "A"
[[quadrants]]
label = "B"
[[quadrants]]
label = "C"
[[quadrants]]
label = "D"

[[items]]
label = "orphan"
"#;
        assert!(parse(input).is_err(), "matrix item must declare a quadrant");
    }

    #[test]
    fn parse_matrix_rejects_too_many_items_per_quadrant() {
        let mut input = String::from("kind = \"matrix\"\nx_axis = \"X\"\ny_axis = \"Y\"\n");
        for label in ["A", "B", "C", "D"] {
            input.push_str(&format!("[[quadrants]]\nlabel = \"{label}\"\n"));
        }
        for i in 0..7 {
            input.push_str(&format!(
                "[[items]]\nlabel = \"I{i}\"\nquadrant = \"top-left\"\n"
            ));
        }
        assert!(
            parse(&input).is_err(),
            "more than 6 items in one quadrant should be rejected"
        );
    }

    #[test]
    fn parse_matrix_without_items_still_works() {
        // Backward compatibility: label-only quadrants, no items.
        let input = "kind = \"matrix\"\nx_axis = \"X\"\ny_axis = \"Y\"\n\n[[quadrants]]\nlabel = \"Q1\"\n\n[[quadrants]]\nlabel = \"Q2\"\n\n[[quadrants]]\nlabel = \"Q3\"\n\n[[quadrants]]\nlabel = \"Q4\"\n";
        let diagram = parse(input).unwrap();
        let Diagram::Matrix(d) = diagram else {
            panic!()
        };
        assert!(d.items.is_empty());
    }

    #[test]
    fn parse_flow_funnel_rejects_more_than_10_items() {
        let mut input = "kind = \"flow\"\nview = \"funnel\"\n".to_string();
        for i in 0..11 {
            input.push_str(&format!("[[items]]\nlabel = \"Stage {}\"\n", i));
        }
        let err = parse(&input).unwrap_err();
        assert!(
            err.to_string().contains("items"),
            "error should mention 'items'"
        );
    }

    #[test]
    fn parse_flow_funnel_accepts_exactly_10_items() {
        let mut input = "kind = \"flow\"\nview = \"funnel\"\n".to_string();
        for i in 0..10 {
            input.push_str(&format!("[[items]]\nlabel = \"Stage {}\"\n", i));
        }
        assert!(parse(&input).is_ok(), "10 funnel stages should be accepted");
    }

    // --- JSON parsing ---

    #[test]
    fn parse_json_rejects_unknown_kind() {
        let input = r#"{"kind": "foobar", "items": []}"#;
        assert!(parse_json(input).is_err());
    }

    #[test]
    fn parse_json_valid_flow_process() {
        let input = r#"{"kind": "flow", "items": [{"label": "Plan"}, {"label": "Do"}]}"#;
        let diagram = parse_json(input).unwrap();
        let Diagram::Flow(d) = diagram else { panic!() };
        assert_eq!(d.view, FlowView::Process);
    }

    #[test]
    fn parse_json_sequence_gives_deprecation_hint() {
        let input = r#"{"kind": "sequence", "items": [{"label": "A"}]}"#;
        let err = parse_json(input).unwrap_err();
        assert!(err.to_string().contains("renamed to `flow`"));
    }

    #[test]
    fn parse_auto_dispatches_toml_flow() {
        let input = "kind = \"flow\"\n\n[[items]]\nlabel = \"A\"\n\n[[items]]\nlabel = \"B\"\n";
        let diagram = parse_auto(input).unwrap();
        assert!(matches!(diagram, Diagram::Flow(_)));
    }

    #[test]
    fn parse_auto_json_with_leading_whitespace() {
        let input = "  \n{\"kind\":\"flow\",\"items\":[{\"label\":\"A\"},{\"label\":\"B\"}]}";
        let diagram = parse_auto(input).unwrap();
        assert!(matches!(diagram, Diagram::Flow(_)));
    }

    // --- Timeline partial dates ---

    #[test]
    fn parse_timeline_accepts_year_only() {
        let input = r#"
kind = "timeline"

[[events]]
date = "2023"
label = "Start"

[[events]]
date = "2024"
label = "End"
"#;
        let diagram = parse(input).unwrap();
        let Diagram::Timeline(d) = diagram else {
            panic!("expected Timeline")
        };
        assert_eq!(d.events.len(), 2);
        assert_eq!(d.events[0].when, TimelineWhen::Point("2023".into()));
    }

    #[test]
    fn parse_timeline_accepts_year_month() {
        let input = r#"
kind = "timeline"

[[events]]
date = "2024-01"
label = "Q1"

[[events]]
date = "2024-06"
label = "Q2"
"#;
        let diagram = parse(input).unwrap();
        assert!(matches!(diagram, Diagram::Timeline(_)));
    }

    #[test]
    fn parse_timeline_mixed_formats_sort_correctly() {
        let input = r#"
kind = "timeline"

[[events]]
date = "2025"
label = "Later"

[[events]]
date = "2023-06"
label = "Middle"

[[events]]
date = "2022-01-01"
label = "First"
"#;
        let diagram = parse(input).unwrap();
        let Diagram::Timeline(d) = diagram else {
            panic!()
        };
        assert_eq!(d.events[0].when.start(), "2022-01-01");
        assert_eq!(d.events[1].when.start(), "2023-06");
        assert_eq!(d.events[2].when.start(), "2025");
    }

    // --- Timeline periods (start/end) ---

    fn timeline(events: &str) -> Result<Diagram, DeclartError> {
        parse(&format!(
            "kind = \"timeline\"
{events}"
        ))
    }

    #[test]
    fn parse_timeline_accepts_period_and_milestone() {
        let d = timeline(
            r#"
[[events]]
start = "2024-02"
end = "2024-03"
label = "Beta"

[[events]]
date = "2024-01-15"
label = "Alpha"
"#,
        )
        .unwrap();
        let Diagram::Timeline(d) = d else { panic!() };
        assert_eq!(d.events[0].label, "Alpha", "events sort by start date");
        assert_eq!(
            d.events[1].when,
            TimelineWhen::Span {
                start: "2024-02".into(),
                end: "2024-03".into()
            }
        );
    }

    #[test]
    fn parse_timeline_period_end_is_inclusive() {
        // Same month, and an end coarser than a start inside it, are both valid periods.
        assert!(timeline(
            "[[events]]
start = \"2024-03\"
end = \"2024-03\"
label = \"A\"
[[events]]
date = \"2025\"
label = \"B\"
"
        )
        .is_ok());
        assert!(timeline(
            "[[events]]
start = \"2024-03-15\"
end = \"2024-03\"
label = \"A\"
[[events]]
date = \"2025\"
label = \"B\"
"
        )
        .is_ok());
    }

    #[test]
    fn parse_timeline_rejects_end_before_start() {
        let err = timeline(
            "[[events]]
start = \"2024-05\"
end = \"2024-04-30\"
label = \"A\"
[[events]]
date = \"2025\"
label = \"B\"
",
        )
        .unwrap_err();
        assert!(err.to_string().contains("`end`"), "{err}");
    }

    #[test]
    fn parse_timeline_rejects_invalid_event_shapes() {
        let cases = [
            (
                "date = \"2024\"
start = \"2024\"
end = \"2025\"",
                "combined",
            ),
            ("start = \"2024\"", "together"),
            ("end = \"2024\"", "together"),
            ("", "no date"),
        ];
        for (fields, expected) in cases {
            let err = timeline(&format!(
                "[[events]]
{fields}
label = \"A\"
[[events]]
date = \"2025\"
label = \"B\"
"
            ))
            .unwrap_err();
            assert!(err.to_string().contains(expected), "`{fields}` → {err}");
        }
    }

    #[test]
    fn parse_timeline_rejects_out_of_range_dates() {
        for bad in ["2024-13", "2024-02-30"] {
            assert!(
                timeline(&format!(
                    "[[events]]
date = \"{bad}\"
label = \"A\"
[[events]]
date = \"2025\"
label = \"B\"
"
                ))
                .is_err(),
                "{bad}"
            );
        }
    }

    #[test]
    fn parse_timeline_rejects_invalid_format() {
        let input = r#"
kind = "timeline"

[[events]]
date = "January 2024"
label = "Bad"

[[events]]
date = "2024-01-01"
label = "Good"
"#;
        assert!(parse(input).is_err());
    }

    // --- Comparison table ---

    const VALID_COMPARISON: &str = r#"
kind = "comparison"
title = "Framework Comparison"

[[columns]]
label = "Performance"

[[columns]]
label = "Ecosystem"
emphasis = "primary"

[[rows]]
label = "React"
cells = ["★★★★", "★★★★★"]

[[rows]]
label = "Vue"
cells = ["", "★★★"]
"#;

    fn comparison(input: &str) -> crate::model::ComparisonDiagram {
        match parse_auto(input).unwrap() {
            Diagram::Comparison(d) => d,
            _ => panic!("expected Comparison"),
        }
    }

    #[test]
    fn comparison_rows_hold_their_cells_in_column_order() {
        let d = comparison(VALID_COMPARISON);
        assert_eq!(d.columns[1].emphasis, Some(crate::model::Emphasis::Primary));
        assert_eq!(d.rows[0].cells, ["★★★★", "★★★★★"]);
        assert_eq!(d.rows[1].cells, ["", "★★★"]);
        let d = comparison(
            r#"{"kind":"comparison","columns":[{"label":"label"}],"rows":[{"label":"React","cells":["Fast"]}]}"#,
        );
        assert_eq!(d.rows[0].cells, ["Fast"]);
    }

    #[test]
    fn comparison_rejects_a_row_with_too_few_or_too_many_cells() {
        for cells in [r#"["a"]"#, r#"["a", "b", "c"]"#] {
            let input = VALID_COMPARISON.replace(r#"["", "★★★"]"#, cells);
            let e = parse(&input).unwrap_err().to_string();
            assert!(
                e.contains("`Vue`") && e.contains("Performance, Ecosystem"),
                "{e}"
            );
        }
    }

    #[test]
    fn comparison_rows_that_name_their_cells_are_told_how_to_change() {
        let toml = "kind = \"comparison\"\n[[columns]]\nlabel = \"Cost\"\n[[columns]]\nlabel = \"Lead time\"\n[[rows]]\nlabel = \"A\"\n\"Lead time\" = \"3 weeks\"\n";
        let json = r#"{"kind":"comparison","columns":[{"label":"Cost"},{"label":"Lead time"}],"rows":[{"label":"A","Lead time":"3 weeks"}]}"#;
        for input in [toml, json] {
            let e = parse_auto(input).unwrap_err().to_string();
            assert!(
                e.contains("cells = [...]") && e.contains("Cost, Lead time"),
                "{e}"
            );
        }
        // A key that is no column is an ordinary unknown field.
        let e = parse(&toml.replace("\"Lead time\" = ", "nope = "))
            .unwrap_err()
            .to_string();
        assert!(e.contains("unknown field `nope`"), "{e}");
    }

    #[test]
    fn comparison_rejects_no_rows_and_too_many_columns() {
        assert!(parse("kind = \"comparison\"\n[[columns]]\nlabel = \"X\"\n").is_err());
        let table = |n: usize| {
            let columns: String = (0..n)
                .map(|i| format!("[[columns]]\nlabel = \"C{i}\"\n"))
                .collect();
            format!(
                "kind = \"comparison\"\n{columns}[[rows]]\nlabel = \"A\"\ncells = {:?}\n",
                vec!["x"; n]
            )
        };
        assert!(parse(&table(super::COMPARISON_MAX_COLUMNS)).is_ok());
        assert!(parse(&table(super::COMPARISON_MAX_COLUMNS + 1)).is_err());
    }

    #[test]
    fn parse_rejects_unknown_kind() {
        let input = "kind = \"diagram\"\n\n[[items]]\nlabel = \"Item\"\n";
        assert!(parse(input).is_err());
    }

    // --- system tests ---

    fn system(body: &str) -> String {
        format!("kind = \"system\"\n{body}")
    }

    const TWO_NODES: &str =
        "[[nodes]]\nid = \"a\"\nlabel = \"A\"\n[[nodes]]\nid = \"b\"\nlabel = \"B\"\n";

    #[test]
    fn parse_system_basic() {
        let input = system(&format!(
            "{TWO_NODES}[[links]]\nfrom = \"a\"\nto = \"b\"\nlabel = \"calls\"\nrelation = \"indirect\"\ndirection = \"both\"\n"
        ));
        let Diagram::System(d) = parse(&input).unwrap() else {
            panic!("expected System")
        };
        assert_eq!(d.nodes.len(), 2);
        assert_eq!(d.links[0].relation, crate::model::LinkRelation::Indirect);
        assert_eq!(d.links[0].direction, crate::model::LinkDirection::Both);
    }

    #[test]
    fn parse_system_link_may_end_at_a_group() {
        let input = system("[[groups]]\nid = \"zone\"\nlabel = \"Zone\"\n[[nodes]]\nid = \"a\"\nlabel = \"A\"\ngroup = \"zone\"\n[[nodes]]\nid = \"b\"\nlabel = \"B\"\n[[links]]\nfrom = \"b\"\nto = \"zone\"\n");
        assert!(parse(&input).is_ok());
    }

    #[test]
    fn parse_system_rejects_a_link_between_a_group_and_its_member() {
        let input = system(
            "[[groups]]\nid = \"zone\"\nlabel = \"Zone\"\n[[nodes]]\nid = \"a\"\nlabel = \"A\"\ngroup = \"zone\"\n[[nodes]]\nid = \"b\"\nlabel = \"B\"\n[[links]]\nfrom = \"a\"\nto = \"zone\"\n",
        );
        assert!(parse(&input).is_err());
    }

    #[test]
    fn parse_system_rejects_a_self_link_and_an_unknown_end() {
        assert!(parse(&system(&format!(
            "{TWO_NODES}[[links]]\nfrom = \"a\"\nto = \"a\"\n"
        )))
        .is_err());
        assert!(parse(&system(&format!(
            "{TWO_NODES}[[links]]\nfrom = \"a\"\nto = \"zzz\"\n"
        )))
        .is_err());
    }

    #[test]
    fn parse_system_limits_are_validation_errors_with_a_way_out() {
        let mut nodes = String::new();
        for i in 0..17 {
            nodes.push_str(&format!("[[nodes]]\nid = \"n{i}\"\nlabel = \"N{i}\"\n"));
        }
        let err = parse(&system(&nodes)).unwrap_err().to_string();
        assert!(err.contains("at most 16 nodes"), "{err}");
        assert!(err.contains("split"), "{err}");

        let mut links = String::from(TWO_NODES);
        for _ in 0..25 {
            links.push_str("[[links]]\nfrom = \"a\"\nto = \"b\"\n");
        }
        let err = parse(&system(&links)).unwrap_err().to_string();
        assert!(err.contains("at most 24 links"), "{err}");
    }

    #[test]
    fn parse_system_ids_share_one_namespace() {
        let input = system(&format!(
            "[[groups]]\nid = \"a\"\nlabel = \"G\"\n{TWO_NODES}"
        ));
        assert!(parse(&input).is_err());
    }

    #[test]
    fn parse_system_groups_nest_two_deep_at_most() {
        let two = "[[groups]]\nid = \"g1\"\nlabel = \"1\"\n[[groups]]\nid = \"g2\"\nlabel = \"2\"\nparent = \"g1\"\n";
        assert!(parse(&system(&format!("{two}{TWO_NODES}"))).is_ok());
        let three = format!("{two}[[groups]]\nid = \"g3\"\nlabel = \"3\"\nparent = \"g2\"\n");
        assert!(parse(&system(&format!("{three}{TWO_NODES}"))).is_err());
    }

    #[test]
    fn parse_system_accepts_json() {
        let input = r#"{"kind":"system","nodes":[{"id":"a","label":"A"},{"id":"b","label":"B","role":"store"}],"links":[{"from":"a","to":"b"}]}"#;
        assert!(parse_json(input).is_ok());
    }

    #[test]
    fn kinds_lists_system() {
        assert!(KINDS.contains(&"system"));
    }

    // --- state tests ---

    #[test]
    fn parse_state_basic() {
        let input = r#"
kind = "state"

[[states]]
id = "idle"
label = "Idle"
role = "initial"

[[states]]
id = "done"
label = "Done"
role = "terminal"

[[transitions]]
from = "idle"
to = "done"
trigger = "finish"
"#;
        let diagram = parse(input).unwrap();
        let Diagram::State(d) = diagram else {
            panic!("expected State")
        };
        assert_eq!(d.states.len(), 2);
        assert_eq!(d.transitions[0].trigger.as_deref(), Some("finish"));
        assert!(matches!(d.states[0].role, Some(StateRole::Initial)));
    }

    #[test]
    fn parse_state_rejects_single_state() {
        let input = "kind = \"state\"\n\n[[states]]\nlabel = \"Only\"\n";
        assert!(parse(input).is_err());
    }

    #[test]
    fn parse_state_rejects_multiple_initial() {
        let input = r#"
kind = "state"
[[states]]
label = "A"
role = "initial"
[[states]]
label = "B"
role = "initial"
"#;
        assert!(parse(input).is_err());
    }

    #[test]
    fn parse_state_rejects_unknown_transition_ref() {
        let input = r#"
kind = "state"
[[states]]
label = "A"
[[states]]
label = "B"
[[transitions]]
from = "A"
to = "NONEXISTENT"
"#;
        assert!(parse(input).is_err());
    }

    #[test]
    fn parse_state_allows_multiple_terminal() {
        let input = r#"
kind = "state"
[[states]]
label = "Done"
role = "terminal"
[[states]]
label = "Cancelled"
role = "terminal"
"#;
        assert!(parse(input).is_ok());
    }

    #[test]
    fn parse_state_self_loop_valid() {
        let input = r#"
kind = "state"
[[states]]
id = "s1"
label = "Retrying"
[[states]]
label = "Done"
[[transitions]]
from = "s1"
to = "s1"
trigger = "retry"
[[transitions]]
from = "s1"
to = "Done"
trigger = "success"
"#;
        assert!(parse(input).is_ok());
    }

    #[test]
    fn parse_state_no_transitions_valid() {
        let input = r#"
kind = "state"
[[states]]
label = "Pending"
[[states]]
label = "Active"
"#;
        assert!(parse(input).is_ok());
    }

    #[test]
    fn parse_state_rejects_duplicate_label() {
        let input = r#"
kind = "state"
[[states]]
label = "Ready"
[[states]]
label = "Ready"
"#;
        assert!(parse(input).is_err());
    }

    #[test]
    fn unknown_kind_hint_includes_state() {
        let err = parse("kind = \"unknown\"\n").unwrap_err();
        assert!(
            err.to_string().contains("state"),
            "hint should list 'state'"
        );
    }
}
