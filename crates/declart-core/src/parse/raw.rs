use serde::Deserialize;

/// Minimal probe to extract the `kind` field without rejecting extra fields.
#[derive(Deserialize, Debug)]
pub struct KindProbe {
    pub kind: String,
}

/// Raw representation of a flow diagram item. Includes `actor` for the swimlane view.
#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct RawFlowItem {
    pub label: String,
    pub emphasis: Option<String>,
    pub status: Option<String>,
    pub actor: Option<String>,
}

/// Raw representation for `flow` kind.
#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct RawFlowDiagram {
    pub kind: String,
    pub view: Option<String>,
    pub title: Option<String>,
    pub lang: Option<String>,
    #[serde(default)]
    pub items: Vec<RawFlowItem>,
}

/// Raw representation for `tier` kind.
#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct RawTierDiagram {
    pub kind: String,
    pub view: Option<String>,
    pub title: Option<String>,
    pub lang: Option<String>,
    #[serde(default)]
    pub items: Vec<RawItem>,
}

/// Raw representation for the matrix kind.
#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct RawMatrixDiagram {
    pub kind: String, // consumed by deny_unknown_fields; value already known from KindProbe
    pub title: Option<String>,
    pub lang: Option<String>,
    pub x_axis: String,
    pub y_axis: String,
    pub x_low: Option<String>,
    pub x_high: Option<String>,
    pub y_low: Option<String>,
    pub y_high: Option<String>,
    #[serde(default)]
    pub quadrants: Vec<RawQuadrant>,
    #[serde(default)]
    pub items: Vec<RawMatrixItem>,
}

/// An item classified into a matrix quadrant. `quadrant` references a quadrant by position name.
#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct RawMatrixItem {
    pub label: String,
    pub emphasis: Option<String>,
    pub status: Option<String>,
    pub quadrant: String,
}

#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct RawItem {
    pub label: String,
    pub emphasis: Option<String>,
    pub status: Option<String>,
}

#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct RawQuadrant {
    pub label: String,
    pub emphasis: Option<String>,
    pub status: Option<String>,
    pub position: Option<String>,
}

/// Raw representation for the hub_spoke kind.
#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct RawHubSpokeDiagram {
    pub kind: String,
    pub title: Option<String>,
    pub lang: Option<String>,
    pub center: String,
    #[serde(default)]
    pub spokes: Vec<RawItem>,
}

/// Raw representation for the venn kind.
#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct RawVennDiagram {
    pub kind: String,
    pub view: Option<String>,
    pub title: Option<String>,
    pub lang: Option<String>,
    #[serde(default)]
    pub sets: Vec<RawVennSet>,
    #[serde(default)]
    pub intersections: Vec<RawVennIntersection>,
}

#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct RawVennSet {
    pub label: String,
}

#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct RawVennIntersection {
    pub sets: Vec<String>,
    pub label: String,
}

/// Raw representation for the timeline kind.
#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct RawTimelineDiagram {
    pub kind: String,
    pub view: Option<String>,
    pub title: Option<String>,
    pub lang: Option<String>,
    #[serde(default)]
    pub events: Vec<RawTimelineEvent>,
}

#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct RawTimelineEvent {
    pub date: Option<String>,
    pub start: Option<String>,
    pub end: Option<String>,
    pub label: String,
    pub emphasis: Option<String>,
    pub status: Option<String>,
}

/// Raw representation for `hierarchy` kind.
#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct RawHierarchyDiagram {
    pub kind: String,
    pub view: Option<String>,
    pub title: Option<String>,
    pub lang: Option<String>,
    pub effect: Option<String>,
    #[serde(default)]
    pub nodes: Vec<RawHierarchyNode>,
}

#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct RawHierarchyNode {
    pub label: String,
    pub id: Option<String>,
    pub parent: Option<String>,
    pub answer: Option<String>,
}

/// Raw representation for the comparison kind. A row lists its cells in the order of the columns.
#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct RawComparisonDiagram {
    pub kind: String,
    pub title: Option<String>,
    pub lang: Option<String>,
    #[serde(default)]
    pub columns: Vec<RawComparisonColumn>,
    #[serde(default)]
    pub rows: Vec<RawComparisonRow>,
}

#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct RawComparisonColumn {
    pub label: String,
    pub emphasis: Option<String>,
}

#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct RawComparisonRow {
    pub label: String,
    pub emphasis: Option<String>,
    pub cells: Vec<String>,
}

/// The shape rows had before `cells`: one key per column, named by the column's label. Read only to
/// tell the writer of such a declaration how to change it.
#[derive(Deserialize, Debug)]
pub struct KeyedComparison {
    #[serde(default)]
    pub columns: Vec<KeyedComparisonColumn>,
    #[serde(default)]
    pub rows: Vec<std::collections::BTreeMap<String, serde::de::IgnoredAny>>,
}

#[derive(Deserialize, Debug)]
pub struct KeyedComparisonColumn {
    pub label: String,
}

/// Raw representation for `state` kind.
#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct RawStateDiagram {
    pub kind: String,
    pub title: Option<String>,
    pub lang: Option<String>,
    #[serde(default)]
    pub states: Vec<RawStateNode>,
    #[serde(default)]
    pub transitions: Vec<RawStateTransition>,
}

#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct RawStateNode {
    pub label: String,
    pub id: Option<String>,
    pub role: Option<String>,
}

#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct RawStateTransition {
    pub from: String,
    pub to: String,
    pub trigger: Option<String>,
    #[serde(rename = "type", default)]
    pub kind: Option<String>,
}

#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct RawSystemDiagram {
    pub kind: String,
    pub title: Option<String>,
    pub lang: Option<String>,
    #[serde(default)]
    pub groups: Vec<RawSystemGroup>,
    #[serde(default)]
    pub nodes: Vec<RawSystemNode>,
    #[serde(default)]
    pub links: Vec<RawSystemLink>,
}

#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct RawSystemGroup {
    pub id: String,
    pub label: String,
    pub parent: Option<String>,
}

#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct RawSystemNode {
    pub id: String,
    pub label: String,
    pub group: Option<String>,
    pub role: Option<String>,
    pub emphasis: Option<String>,
    pub status: Option<String>,
}

#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct RawSystemLink {
    pub from: String,
    pub to: String,
    pub label: Option<String>,
    pub direction: Option<String>,
    pub relation: Option<String>,
}

/// Raw representation for the fields kind.
#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct RawFieldsDiagram {
    pub kind: String,
    pub title: Option<String>,
    pub lang: Option<String>,
    pub word: Option<i64>,
    #[serde(default)]
    pub fields: Vec<RawFieldsPart>,
}

#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct RawFieldsPart {
    pub label: String,
    pub length: Option<i64>,
    pub emphasis: Option<String>,
}

/// Raw representation for the stack kind.
#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct RawStackDiagram {
    pub kind: String,
    pub title: Option<String>,
    pub lang: Option<String>,
    #[serde(default)]
    pub stacks: Vec<RawStack>,
    #[serde(default)]
    pub layers: Vec<RawStackLayer>,
}

#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct RawStack {
    pub label: String,
}

/// A layer, listed from the top of its stack to the bottom. `covers` names layers of the first stack.
#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct RawStackLayer {
    pub stack: String,
    pub label: String,
    pub covers: Option<Vec<String>>,
    pub emphasis: Option<String>,
}
