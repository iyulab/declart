/// Optional visual weight hint applied to an item.
#[derive(Debug, Clone, PartialEq)]
pub enum Emphasis {
    /// Most important item — rendered with outline stroke and bold text.
    Primary,
    /// Secondary importance — rendered with a lighter color tint.
    Secondary,
}

/// Optional semantic condition of an item, orthogonal to [`Emphasis`].
///
/// Where `emphasis` expresses *importance*, `status` expresses *health/severity* — the
/// "traffic-light" signal common in reports. The engine renders it as a small corner marker,
/// not by recoloring the item, so an item can carry both an emphasis and a status at once.
#[derive(Debug, Clone, PartialEq)]
pub enum Status {
    /// Explicitly good / done — green marker.
    Success,
    /// Assessed as nominal — no marker (the unmarked baseline).
    Normal,
    /// Needs attention — amber marker.
    Warning,
    /// Failing / blocked / urgent — red marker.
    Critical,
}

/// A labeled item with an optional emphasis hint. Used by Flow diagrams and as spokes/quadrants.
#[derive(Debug, Clone)]
pub struct Item {
    pub label: String,
    pub emphasis: Option<Emphasis>,
    pub status: Option<Status>,
}

/// A labeled item in a flow diagram. `actor` is only used by the `swimlane` view.
#[derive(Debug, Clone)]
pub struct FlowItem {
    pub label: String,
    pub emphasis: Option<Emphasis>,
    pub status: Option<Status>,
    pub actor: Option<String>,
}

/// Model for diagram kinds that use a flat list of items (kept for internal compatibility).
#[derive(Debug, Clone)]
pub struct ItemsDiagram {
    pub title: Option<String>,
    pub items: Vec<Item>,
}

/// View variant for a Flow diagram — determines how the flat item list is rendered.
#[derive(Debug, Clone, PartialEq)]
pub enum FlowView {
    Process,
    Cycle,
    Funnel,
    Swimlane,
}

/// Model for Flow diagrams (process / cycle / funnel / swimlane views).
#[derive(Debug, Clone)]
pub struct FlowDiagram {
    pub title: Option<String>,
    /// Language of the diagram's text, a BCP 47 tag (`en`, `ko`); decides the language of the
    /// text equivalent (`<title>`, `<desc>`) and sets `lang` on the SVG root. `None` is English.
    pub lang: Option<String>,
    pub view: FlowView,
    pub items: Vec<FlowItem>,
}

/// View variant for a Tier diagram.
#[derive(Debug, Clone, PartialEq)]
pub enum TierView {
    /// Stacked layers from apex (first) to base (last).
    Pyramid,
    /// Nested concentric rings from core (first, innermost) to periphery (last, outermost) —
    /// expresses containment/dependency (onion model). Same data structure as `Pyramid`.
    Concentric,
}

/// Model for Tier diagrams — ranked levels rendered as stacked layers.
#[derive(Debug, Clone)]
pub struct TierDiagram {
    pub title: Option<String>,
    /// Language of the diagram's text, a BCP 47 tag (`en`, `ko`); decides the language of the
    /// text equivalent (`<title>`, `<desc>`) and sets `lang` on the SVG root. `None` is English.
    pub lang: Option<String>,
    pub view: TierView,
    pub items: Vec<Item>,
}

/// View variant for a Hierarchy diagram — determines how the node tree is rendered.
#[derive(Debug, Clone, PartialEq)]
pub enum HierarchyView {
    OrgChart,
    Fishbone,
    MindMap,
    Decision,
}

/// A single node in a hierarchy diagram.
/// `id` (if set) is the stable identifier for `parent` references; otherwise `label` is used.
/// `parent` references another node's `id` (preferred) or `label`.
/// `answer` (decision view only) is the answer to the parent's question that leads here.
#[derive(Debug, Clone)]
pub struct HierarchyNode {
    pub label: String,
    pub id: Option<String>,
    pub parent: Option<String>,
    pub answer: Option<String>,
}

/// Model for Hierarchy diagrams (org_chart / fishbone / mind_map / decision views).
/// `effect` (fishbone only) is the spine-end label; falls back to `title` if absent.
#[derive(Debug, Clone)]
pub struct HierarchyDiagram {
    pub title: Option<String>,
    /// Language of the diagram's text, a BCP 47 tag (`en`, `ko`); decides the language of the
    /// text equivalent (`<title>`, `<desc>`) and sets `lang` on the SVG root. `None` is English.
    pub lang: Option<String>,
    pub effect: Option<String>,
    pub view: HierarchyView,
    pub nodes: Vec<HierarchyNode>,
}

impl HierarchyDiagram {
    /// The index of the node that `parent` of node `i` names: by `id`, else by `label`.
    pub(crate) fn parent_of(&self, i: usize) -> Option<usize> {
        let parent = self.nodes[i].parent.as_deref()?;
        self.nodes
            .iter()
            .position(|n| n.id.as_deref() == Some(parent))
            .or_else(|| self.nodes.iter().position(|n| n.label == parent))
    }

    /// The indexes of the nodes under each node, in the order they are declared.
    pub(crate) fn children(&self) -> Vec<Vec<usize>> {
        let mut children = vec![Vec::new(); self.nodes.len()];
        for i in 0..self.nodes.len() {
            if let Some(parent) = self.parent_of(i) {
                children[parent].push(i);
            }
        }
        children
    }
}

/// An item placed inside a matrix quadrant. `quadrant` is the slot index 0–3
/// ([top-left, top-right, bottom-left, bottom-right]) — a category, never coordinates.
#[derive(Debug, Clone)]
pub struct MatrixItem {
    pub label: String,
    pub emphasis: Option<Emphasis>,
    pub status: Option<Status>,
    /// Slot index 0–3 of the owning quadrant.
    pub quadrant: usize,
}

/// Model for the Matrix 2×2 kind.
#[derive(Debug, Clone)]
pub struct MatrixDiagram {
    pub title: Option<String>,
    /// Language of the diagram's text, a BCP 47 tag (`en`, `ko`); decides the language of the
    /// text equivalent (`<title>`, `<desc>`) and sets `lang` on the SVG root. `None` is English.
    pub lang: Option<String>,
    pub x_axis: String,
    pub y_axis: String,
    /// Optional names for the two ends of each axis. An end without one is not labelled.
    pub x_low: Option<String>,
    pub x_high: Option<String>,
    pub y_low: Option<String>,
    pub y_high: Option<String>,
    /// Exactly 4 quadrants: [top-left, top-right, bottom-left, bottom-right].
    pub quadrants: Vec<Item>,
    /// Optional items classified into quadrants (BCG/Gartner style). Empty for label-only matrices.
    pub items: Vec<MatrixItem>,
}

/// Model for the Hub-and-Spoke kind.
#[derive(Debug, Clone)]
pub struct HubSpokeDiagram {
    pub title: Option<String>,
    /// Language of the diagram's text, a BCP 47 tag (`en`, `ko`); decides the language of the
    /// text equivalent (`<title>`, `<desc>`) and sets `lang` on the SVG root. `None` is English.
    pub lang: Option<String>,
    pub center: String,
    pub spokes: Vec<Item>,
}

/// A set in a Venn diagram.
#[derive(Debug, Clone)]
pub struct VennSet {
    pub label: String,
}

/// A labeled intersection region in a Venn diagram.
#[derive(Debug, Clone)]
pub struct VennIntersection {
    pub sets: Vec<String>,
    pub label: String,
}

/// How the sets of a Venn diagram relate.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VennView {
    /// Things may belong to every set at once.
    Overlap,
    /// Three qualities of which any two can be had together, never all three.
    Tradeoff,
}

/// Model for the Venn diagram kind (2–3 sets).
#[derive(Debug, Clone)]
pub struct VennDiagram {
    pub title: Option<String>,
    /// Language of the diagram's text, a BCP 47 tag (`en`, `ko`); decides the language of the
    /// text equivalent (`<title>`, `<desc>`) and sets `lang` on the SVG root. `None` is English.
    pub lang: Option<String>,
    pub view: VennView,
    pub sets: Vec<VennSet>,
    pub intersections: Vec<VennIntersection>,
}

/// When a timeline event happens: a single date (milestone) or an inclusive period.
///
/// Dates are `YYYY`, `YYYY-MM`, or `YYYY-MM-DD` strings exactly as declared; in the `ordinal` view
/// they are the names of the points in the order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TimelineWhen {
    /// A milestone at one date.
    Point(String),
    /// A period from `start` through `end`, both inclusive at their own precision.
    Span { start: String, end: String },
}

impl TimelineWhen {
    /// The date the event begins — the point itself, or the period start.
    pub fn start(&self) -> &str {
        match self {
            TimelineWhen::Point(date) => date,
            TimelineWhen::Span { start, .. } => start,
        }
    }
}

/// A single event on a timeline.
#[derive(Debug, Clone)]
pub struct TimelineEvent {
    pub when: TimelineWhen,
    pub label: String,
    pub emphasis: Option<Emphasis>,
    pub status: Option<Status>,
}

/// View variant for a Timeline diagram — what a `date` is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimelineView {
    /// Calendar dates, placed in proportion to the time between them.
    Calendar,
    /// Names, placed at equal distances in the order they are declared.
    Ordinal,
}

/// Model for the Timeline kind.
#[derive(Debug, Clone)]
pub struct TimelineDiagram {
    pub title: Option<String>,
    /// Language of the diagram's text, a BCP 47 tag (`en`, `ko`); decides the language of the
    /// text equivalent (`<title>`, `<desc>`) and sets `lang` on the SVG root. `None` is English.
    pub lang: Option<String>,
    pub view: TimelineView,
    pub events: Vec<TimelineEvent>,
}

/// A single cause branch in a fishbone diagram (may have sub-causes).
/// Internal bridge type used by the render layer.
#[derive(Debug, Clone)]
pub(crate) struct FishboneCause {
    pub label: String,
    pub items: Vec<Item>,
}

/// Internal bridge model for the Fishbone render path.
#[derive(Debug, Clone)]
pub(crate) struct FishboneDiagram {
    pub title: Option<String>,
    pub effect: String,
    pub causes: Vec<FishboneCause>,
}

/// A single node in an org chart. Internal bridge type used by the render layer.
#[derive(Debug, Clone)]
pub(crate) struct OrgChartNode {
    pub label: String,
    /// `None` for the root node; references `label` of the parent node for all others.
    pub parent: Option<String>,
}

/// Internal bridge model for the OrgChart render path.
#[derive(Debug, Clone)]
pub(crate) struct OrgChartDiagram {
    pub title: Option<String>,
    pub nodes: Vec<OrgChartNode>,
}

/// A column of a comparison table.
#[derive(Debug, Clone)]
pub struct ComparisonColumn {
    pub label: String,
    pub emphasis: Option<Emphasis>,
}

/// A row of a comparison table.
#[derive(Debug, Clone)]
pub struct ComparisonRow {
    pub label: String,
    pub emphasis: Option<Emphasis>,
    /// One text per column, in the order of the columns. An empty text is an empty cell.
    pub cells: Vec<String>,
}

/// Model for the Comparison table kind — rows × columns of text.
#[derive(Debug, Clone)]
pub struct ComparisonDiagram {
    pub title: Option<String>,
    /// Language of the diagram's text, a BCP 47 tag (`en`, `ko`); decides the language of the
    /// text equivalent (`<title>`, `<desc>`) and sets `lang` on the SVG root. `None` is English.
    pub lang: Option<String>,
    /// Criteria / attributes / points in time.
    pub columns: Vec<ComparisonColumn>,
    /// The items compared.
    pub rows: Vec<ComparisonRow>,
}

/// One of the stacks of layers standing side by side.
#[derive(Debug, Clone)]
pub struct Stack {
    pub label: String,
    /// From top to bottom.
    pub layers: Vec<StackLayer>,
}

/// A layer of a stack.
#[derive(Debug, Clone)]
pub struct StackLayer {
    pub label: String,
    pub emphasis: Option<Emphasis>,
    /// The layers of the first stack this one corresponds to, as positions in it.
    pub covers: Option<std::ops::Range<usize>>,
}

/// One part of what a [`FieldsDiagram`] divides. Only the last part may lack a `length` that the
/// others have: its length is open.
#[derive(Debug, Clone)]
pub struct FieldsPart {
    pub label: String,
    pub length: Option<u64>,
    pub emphasis: Option<Emphasis>,
}

/// Model for the Fields kind — one thing divided without gaps into parts, in order: a packet
/// header, an instruction, an address. `word` is the length of a row.
#[derive(Debug, Clone)]
pub struct FieldsDiagram {
    pub title: Option<String>,
    /// Language of the diagram's text, a BCP 47 tag (`en`, `ko`); decides the language of the
    /// text equivalent (`<title>`, `<desc>`) and sets `lang` on the SVG root. `None` is English.
    pub lang: Option<String>,
    pub word: Option<u64>,
    pub fields: Vec<FieldsPart>,
}

/// Model for the Stack kind — two or three stacks of layers, compared side by side.
#[derive(Debug, Clone)]
pub struct StackDiagram {
    pub title: Option<String>,
    /// Language of the diagram's text, a BCP 47 tag (`en`, `ko`); decides the language of the
    /// text equivalent (`<title>`, `<desc>`) and sets `lang` on the SVG root. `None` is English.
    pub lang: Option<String>,
    pub stacks: Vec<Stack>,
}

/// Semantic lifecycle role for a state node.
#[derive(Debug, Clone, PartialEq)]
pub enum StateRole {
    /// Entry point of the lifecycle — at most one per diagram.
    Initial,
    /// Exit point(s) of the lifecycle — multiple allowed.
    Terminal,
}

/// Semantic type of a state transition.
#[derive(Debug, Clone, PartialEq)]
pub enum TransitionKind {
    /// Normal (happy-path) transition.
    Normal,
    /// Error, rollback, or abnormal exit path.
    Exception,
}

/// A state in a state diagram.
#[derive(Debug, Clone)]
pub struct StateNode {
    pub label: String,
    /// Stable identifier for `from`/`to` references; falls back to `label` if absent.
    pub id: Option<String>,
    pub role: Option<StateRole>,
}

/// A directed transition between two states.
#[derive(Debug, Clone)]
pub struct StateTransition {
    /// `id` (preferred) or `label` of source state.
    pub from: String,
    /// `id` (preferred) or `label` of target state.
    pub to: String,
    /// Event or condition that causes this transition (optional — omit for unconditional).
    pub trigger: Option<String>,
    pub kind: TransitionKind,
}

/// Model for the State diagram kind.
#[derive(Debug, Clone)]
pub struct StateDiagram {
    pub title: Option<String>,
    /// Language of the diagram's text, a BCP 47 tag (`en`, `ko`); decides the language of the
    /// text equivalent (`<title>`, `<desc>`) and sets `lang` on the SVG root. `None` is English.
    pub lang: Option<String>,
    pub states: Vec<StateNode>,
    pub transitions: Vec<StateTransition>,
}

/// What a system node stands for, when it is not an ordinary component.
#[derive(Debug, Clone, PartialEq)]
pub enum SystemRole {
    /// Holds data — a database, queue or file store.
    Store,
    /// Outside the system's control — a third party or another organisation.
    External,
    /// A person or a client that acts on the system.
    Actor,
}

/// Which way a system link points.
#[derive(Debug, Clone, PartialEq)]
pub enum LinkDirection {
    /// From `from` to `to` (the default).
    Forward,
    /// Both ways.
    Both,
    /// An association without a direction.
    None,
}

/// How tightly a system link binds its ends.
#[derive(Debug, Clone, PartialEq)]
pub enum LinkRelation {
    /// A call, a flow of data or a containment — drawn as a solid line (the default).
    Direct,
    /// Asynchronous, optional or conditional — drawn as a dashed line.
    Indirect,
}

/// A boundary in a system diagram that groups nodes (and, one level down, other groups).
#[derive(Debug, Clone)]
pub struct SystemGroup {
    pub id: String,
    pub label: String,
    /// The enclosing group's `id`, when this group sits inside another one.
    pub parent: Option<String>,
}

/// A component in a system diagram.
#[derive(Debug, Clone)]
pub struct SystemNode {
    pub id: String,
    pub label: String,
    /// The `id` of the group this node sits in.
    pub group: Option<String>,
    pub role: Option<SystemRole>,
    pub emphasis: Option<Emphasis>,
    pub status: Option<Status>,
}

/// A connection between two nodes — or between a node and a whole group.
#[derive(Debug, Clone)]
pub struct SystemLink {
    /// A node or group `id`.
    pub from: String,
    /// A node or group `id`.
    pub to: String,
    pub label: Option<String>,
    pub direction: LinkDirection,
    pub relation: LinkRelation,
}

/// Model for the System diagram kind: grouped components joined by labelled links.
#[derive(Debug, Clone)]
pub struct SystemDiagram {
    pub title: Option<String>,
    /// Language of the diagram's text, a BCP 47 tag (`en`, `ko`); decides the language of the
    /// text equivalent (`<title>`, `<desc>`) and sets `lang` on the SVG root. `None` is English.
    pub lang: Option<String>,
    pub groups: Vec<SystemGroup>,
    pub nodes: Vec<SystemNode>,
    pub links: Vec<SystemLink>,
}

/// The parsed, validated representation of a diagram declaration.
#[derive(Debug, Clone)]
pub enum Diagram {
    Flow(FlowDiagram),
    Tier(TierDiagram),
    Hierarchy(HierarchyDiagram),
    Matrix(MatrixDiagram),
    HubSpoke(HubSpokeDiagram),
    Venn(VennDiagram),
    Timeline(TimelineDiagram),
    Comparison(ComparisonDiagram),
    State(StateDiagram),
    System(SystemDiagram),
    Stack(StackDiagram),
    Fields(FieldsDiagram),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn items_diagram_holds_items() {
        let d = ItemsDiagram {
            title: Some("Test".to_string()),
            items: vec![
                Item {
                    label: "Top".to_string(),
                    emphasis: None,
                    status: None,
                },
                Item {
                    label: "Bottom".to_string(),
                    emphasis: Some(Emphasis::Primary),
                    status: None,
                },
            ],
        };
        assert_eq!(d.items.len(), 2);
        assert_eq!(d.items[0].label, "Top");
        assert_eq!(d.items[1].emphasis, Some(Emphasis::Primary));
    }

    #[test]
    fn matrix_diagram_holds_quadrants() {
        let d = MatrixDiagram {
            lang: None,
            title: None,
            x_axis: "Effort".to_string(),
            y_axis: "Impact".to_string(),
            x_low: None,
            x_high: None,
            y_low: None,
            y_high: None,
            quadrants: (0..4)
                .map(|i| Item {
                    label: format!("Q{}", i + 1),
                    emphasis: None,
                    status: None,
                })
                .collect(),
            items: vec![],
        };
        assert_eq!(d.quadrants.len(), 4);
        assert_eq!(d.x_axis, "Effort");
    }

    #[test]
    fn flow_diagram_holds_view_and_items() {
        let d = FlowDiagram {
            lang: None,
            title: Some("PDCA".to_string()),
            view: FlowView::Cycle,
            items: vec![FlowItem {
                label: "Plan".to_string(),
                emphasis: None,
                status: None,
                actor: None,
            }],
        };
        assert_eq!(d.view, FlowView::Cycle);
        assert_eq!(d.items[0].label, "Plan");
    }

    #[test]
    fn flow_item_holds_actor() {
        let fi = FlowItem {
            label: "Buy".to_string(),
            emphasis: None,
            status: None,
            actor: Some("Customer".to_string()),
        };
        assert_eq!(fi.actor.as_deref(), Some("Customer"));
    }

    #[test]
    fn flow_diagram_holds_swimlane_view() {
        let d = FlowDiagram {
            lang: None,
            title: None,
            view: FlowView::Swimlane,
            items: vec![
                FlowItem {
                    label: "A".to_string(),
                    emphasis: None,
                    status: None,
                    actor: Some("X".to_string()),
                },
                FlowItem {
                    label: "B".to_string(),
                    emphasis: None,
                    status: None,
                    actor: Some("Y".to_string()),
                },
            ],
        };
        assert_eq!(d.view, FlowView::Swimlane);
        assert_eq!(d.items[0].actor.as_deref(), Some("X"));
    }

    #[test]
    fn tier_diagram_holds_view_and_items() {
        let d = TierDiagram {
            lang: None,
            title: Some("Maslow".to_string()),
            view: TierView::Pyramid,
            items: vec![Item {
                label: "Top".to_string(),
                emphasis: None,
                status: None,
            }],
        };
        assert_eq!(d.view, TierView::Pyramid);
        assert_eq!(d.items[0].label, "Top");
    }

    #[test]
    fn hierarchy_diagram_holds_view_and_nodes() {
        let d = HierarchyDiagram {
            lang: None,
            title: Some("Org".to_string()),
            effect: None,
            view: HierarchyView::OrgChart,
            nodes: vec![HierarchyNode {
                label: "CEO".to_string(),
                id: None,
                parent: None,
                answer: None,
            }],
        };
        assert_eq!(d.view, HierarchyView::OrgChart);
        assert!(d.nodes[0].parent.is_none());
    }

    #[test]
    fn state_diagram_holds_states_and_transitions() {
        let d = StateDiagram {
            lang: None,
            title: Some("Order".to_string()),
            states: vec![
                StateNode {
                    id: Some("idle".to_string()),
                    label: "Idle".to_string(),
                    role: Some(StateRole::Initial),
                },
                StateNode {
                    id: None,
                    label: "Done".to_string(),
                    role: Some(StateRole::Terminal),
                },
            ],
            transitions: vec![StateTransition {
                from: "idle".to_string(),
                to: "Done".to_string(),
                trigger: Some("finish".to_string()),
                kind: TransitionKind::Normal,
            }],
        };
        assert_eq!(d.states.len(), 2);
        assert_eq!(d.transitions[0].from, "idle");
        assert!(matches!(d.states[0].role, Some(StateRole::Initial)));
    }
}
