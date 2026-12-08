//! Text equivalents of a diagram — the accessible name and description an SVG carries, and
//! the alternative text a page gives a diagram it shows as an image.

use crate::model::{
    Diagram, FlowView, HierarchyDiagram, HierarchyNode, HierarchyView, LinkDirection, LinkRelation,
    StackLayer, StateRole, TierView, TimelineWhen, TransitionKind, VennView,
};

/// A short accessible name for `diagram`: its declared `title`, or its kind and view
/// (`"Process diagram"`) when it has none.
pub fn accessible_name(diagram: &Diagram) -> String {
    if let Some(title) = title(diagram) {
        return title.to_string();
    }
    let kind = match diagram {
        Diagram::Flow(d) => match d.view {
            FlowView::Process => "Process",
            FlowView::Cycle => "Cycle",
            FlowView::Funnel => "Funnel",
            FlowView::Swimlane => "Swimlane",
        },
        Diagram::Tier(d) => match d.view {
            TierView::Pyramid => "Pyramid",
            TierView::Concentric => "Concentric",
        },
        Diagram::Hierarchy(_) => "Hierarchy",
        Diagram::Matrix(_) => "Matrix",
        Diagram::HubSpoke(_) => "Hub and spoke",
        Diagram::Venn(d) => match d.view {
            VennView::Overlap => "Venn",
            VennView::Tradeoff => "Trade-off",
        },
        Diagram::Timeline(_) => "Timeline",
        Diagram::Comparison(_) => "Comparison",
        Diagram::State(_) => "State",
        Diagram::System(_) => "System",
        Diagram::Stack(_) => "Stack",
        Diagram::Fields(_) => "Fields",
    };
    format!("{kind} diagram")
}

/// A one-paragraph text equivalent of `diagram`'s content, in declaration order — the order
/// and structure a reader of the drawing would take in. Use it as alternative text when the
/// SVG is shown as an image (`<img alt>`); the SVG itself carries it as `<desc>`.
///
/// ```
/// let d = declart_core::parse("kind = \"flow\"\n[[items]]\nlabel = \"Upload\"\n[[items]]\nlabel = \"Index\"").unwrap();
/// assert_eq!(declart_core::describe(&d), "Process: Upload → Index.");
/// ```
pub fn describe(diagram: &Diagram) -> String {
    let body = match diagram {
        Diagram::Flow(d) => {
            let labels: Vec<&str> = d.items.iter().map(|i| i.label.as_str()).collect();
            match d.view {
                FlowView::Process => format!("Process: {}", labels.join(" → ")),
                FlowView::Cycle => {
                    let first = labels.first().copied().unwrap_or("");
                    format!("Cycle: {} → {}", labels.join(" → "), first)
                }
                FlowView::Funnel => format!("Funnel, widest first: {}", labels.join(" → ")),
                FlowView::Swimlane => {
                    let steps: Vec<String> = d
                        .items
                        .iter()
                        .map(|i| match &i.actor {
                            Some(actor) => format!("{} ({})", i.label, actor),
                            None => i.label.clone(),
                        })
                        .collect();
                    format!("Swimlane: {}", steps.join(" → "))
                }
            }
        }
        Diagram::Tier(d) => {
            let labels: Vec<&str> = d.items.iter().map(|i| i.label.as_str()).collect();
            match d.view {
                TierView::Pyramid => format!("Pyramid, top to base: {}", labels.join(", ")),
                TierView::Concentric => {
                    format!("Concentric rings, core outward: {}", labels.join(", "))
                }
            }
        }
        Diagram::Hierarchy(d) => hierarchy(d),
        Diagram::Matrix(d) => {
            let names = ["top left", "top right", "bottom left", "bottom right"];
            let quadrants: Vec<String> = d
                .quadrants
                .iter()
                .enumerate()
                .map(|(qi, q)| {
                    let items: Vec<&str> = d
                        .items
                        .iter()
                        .filter(|it| it.quadrant == qi)
                        .map(|it| it.label.as_str())
                        .collect();
                    let place = names.get(qi).copied().unwrap_or("");
                    if items.is_empty() {
                        format!("{} ({})", q.label, place)
                    } else {
                        format!("{} ({}): {}", q.label, place, items.join(", "))
                    }
                })
                .collect();
            format!(
                "Matrix of {} by {}: {}",
                d.x_axis,
                d.y_axis,
                quadrants.join("; ")
            )
        }
        Diagram::HubSpoke(d) => {
            let spokes: Vec<&str> = d.spokes.iter().map(|s| s.label.as_str()).collect();
            format!(
                "{} at the centre, connected to {}",
                d.center,
                spokes.join(", ")
            )
        }
        Diagram::Venn(d) => {
            let sets: Vec<&str> = d.sets.iter().map(|s| s.label.as_str()).collect();
            let (mut text, joined) = match d.view {
                VennView::Overlap => (format!("Venn of {}", sets.join(", ")), " overlap"),
                VennView::Tradeoff => (format!("Two of three: {}", sets.join(", ")), ""),
            };
            for i in &d.intersections {
                text.push_str(&format!("; {}{joined}: {}", i.sets.join(" and "), i.label));
            }
            text
        }
        Diagram::Timeline(d) => {
            let events: Vec<String> = d
                .events
                .iter()
                .map(|e| match &e.when {
                    TimelineWhen::Point(date) => format!("{date} {}", e.label),
                    TimelineWhen::Span { start, end } => format!("{start} to {end} {}", e.label),
                })
                .collect();
            format!("Timeline: {}", events.join("; "))
        }
        Diagram::Fields(d) => {
            let parts: Vec<String> = d
                .fields
                .iter()
                .map(|f| match f.length {
                    Some(length) => format!("{} ({length})", f.label),
                    None => f.label.clone(),
                })
                .collect();
            let rows = d
                .word
                .map(|word| format!(" in rows of {word}"))
                .unwrap_or_default();
            format!("Fields{rows}: {}", parts.join(", "))
        }
        Diagram::Stack(d) => {
            let first = &d.stacks[0].layers;
            let layer = |l: &StackLayer| match &l.covers {
                None => l.label.clone(),
                Some(covered) => {
                    let names: Vec<&str> = first[covered.clone()]
                        .iter()
                        .map(|f| f.label.as_str())
                        .collect();
                    format!("{} (covers {})", l.label, names.join(", "))
                }
            };
            let stacks: Vec<String> = d
                .stacks
                .iter()
                .map(|s| {
                    let layers: Vec<String> = s.layers.iter().map(layer).collect();
                    format!("{}: {}", s.label, layers.join(", "))
                })
                .collect();
            format!("Layers from top to bottom. {}", stacks.join("; "))
        }
        Diagram::Comparison(d) => {
            let names = |labels: Vec<&str>| labels.join(", ");
            let rows: Vec<String> = d
                .rows
                .iter()
                .map(|row| {
                    let cells: Vec<String> = d
                        .columns
                        .iter()
                        .zip(&row.cells)
                        .filter(|(_, cell)| !cell.is_empty())
                        .map(|(column, cell)| format!("{} {}", column.label, cell))
                        .collect();
                    if cells.is_empty() {
                        row.label.clone()
                    } else {
                        format!("{}: {}", row.label, cells.join(", "))
                    }
                })
                .collect();
            format!(
                "Comparison of {} by {}. {}",
                names(d.rows.iter().map(|r| r.label.as_str()).collect()),
                names(d.columns.iter().map(|c| c.label.as_str()).collect()),
                rows.join("; ")
            )
        }
        Diagram::State(d) => {
            let label_of = |key: &str| {
                d.states
                    .iter()
                    .find(|s| s.id.as_deref() == Some(key) || s.label == key)
                    .map(|s| s.label.clone())
                    .unwrap_or_else(|| key.to_string())
            };
            let mut text = format!(
                "States: {}",
                d.states
                    .iter()
                    .map(|s| match s.role {
                        Some(StateRole::Initial) => format!("{} (initial)", s.label),
                        Some(StateRole::Terminal) => format!("{} (final)", s.label),
                        None => s.label.clone(),
                    })
                    .collect::<Vec<_>>()
                    .join(", ")
            );
            let transitions: Vec<String> = d
                .transitions
                .iter()
                .map(|t| {
                    let mut s = format!("{} → {}", label_of(&t.from), label_of(&t.to));
                    if let Some(trigger) = &t.trigger {
                        s.push_str(&format!(" on {trigger}"));
                    }
                    if t.kind == TransitionKind::Exception {
                        s.push_str(" (exception)");
                    }
                    s
                })
                .collect();
            if !transitions.is_empty() {
                text.push_str(&format!(". Transitions: {}", transitions.join("; ")));
            }
            text
        }
        Diagram::System(d) => {
            let label_of = |key: &str| {
                d.nodes
                    .iter()
                    .find(|n| n.id == key)
                    .map(|n| n.label.clone())
                    .or_else(|| {
                        d.groups
                            .iter()
                            .find(|g| g.id == key)
                            .map(|g| g.label.clone())
                    })
                    .unwrap_or_else(|| key.to_string())
            };
            let members = |gid: &str| -> String {
                let mut parts: Vec<String> = d
                    .groups
                    .iter()
                    .filter(|g| g.parent.as_deref() == Some(gid))
                    .map(|g| g.label.clone())
                    .collect();
                parts.extend(
                    d.nodes
                        .iter()
                        .filter(|n| n.group.as_deref() == Some(gid))
                        .map(|n| n.label.clone()),
                );
                parts.join(", ")
            };
            let top: Vec<String> = d
                .groups
                .iter()
                .filter(|g| g.parent.is_none())
                .map(|g| format!("{} ({})", g.label, members(&g.id)))
                .chain(
                    d.nodes
                        .iter()
                        .filter(|n| n.group.is_none())
                        .map(|n| n.label.clone()),
                )
                .collect();
            let mut text = format!("System: {}", top.join(", "));
            let links: Vec<String> = d
                .links
                .iter()
                .map(|l| {
                    let arrow = match l.direction {
                        LinkDirection::Forward => "→",
                        LinkDirection::Both => "↔",
                        LinkDirection::None => "—",
                    };
                    let mut s = format!("{} {} {}", label_of(&l.from), arrow, label_of(&l.to));
                    if let Some(label) = &l.label {
                        s.push_str(&format!(" ({label})"));
                    }
                    if l.relation == LinkRelation::Indirect {
                        s.push_str(" [indirect]");
                    }
                    s
                })
                .collect();
            if !links.is_empty() {
                text.push_str(&format!(". Links: {}", links.join("; ")));
            }
            text
        }
    };
    format!("{body}.")
}

fn title(diagram: &Diagram) -> Option<&str> {
    match diagram {
        Diagram::Flow(d) => d.title.as_deref(),
        Diagram::Tier(d) => d.title.as_deref(),
        Diagram::Hierarchy(d) => d.title.as_deref(),
        Diagram::Matrix(d) => d.title.as_deref(),
        Diagram::HubSpoke(d) => d.title.as_deref(),
        Diagram::Venn(d) => d.title.as_deref(),
        Diagram::Timeline(d) => d.title.as_deref(),
        Diagram::Comparison(d) => d.title.as_deref(),
        Diagram::State(d) => d.title.as_deref(),
        Diagram::System(d) => d.title.as_deref(),
        Diagram::Stack(d) => d.title.as_deref(),
        Diagram::Fields(d) => d.title.as_deref(),
    }
    .filter(|t| !t.trim().is_empty())
}

/// Nested outline: `Root (Child A (Grandchild), Child B)`. Several roots are joined with `;`.
fn hierarchy(d: &HierarchyDiagram) -> String {
    fn outline(nodes: &[HierarchyNode], children: &[Vec<usize>], i: usize, depth: usize) -> String {
        let node = &nodes[i];
        // In a decision the answer that leads to a node comes before it.
        let text = match &node.answer {
            Some(answer) => format!("{answer}: {}", node.label),
            None => node.label.clone(),
        };
        if children[i].is_empty() || depth > 32 {
            return text;
        }
        let below: Vec<String> = children[i]
            .iter()
            .map(|&c| outline(nodes, children, c, depth + 1))
            .collect();
        format!("{text} ({})", below.join(", "))
    }
    let children = d.children();
    let roots: Vec<String> = (0..d.nodes.len())
        .filter(|&i| d.nodes[i].parent.is_none())
        .map(|i| outline(&d.nodes, &children, i, 0))
        .collect();
    // The fishbone view's spine end is `effect`, falling back to `title` as the renderer does.
    let effect = d.effect.as_deref().or(d.title.as_deref());
    let lead = match (&d.view, effect) {
        (HierarchyView::Fishbone, Some(effect)) => format!("Causes of {effect}: "),
        (HierarchyView::MindMap, _) => "Mind map: ".to_string(),
        (HierarchyView::Decision, _) => "Decision: ".to_string(),
        _ => "Hierarchy: ".to_string(),
    };
    format!("{lead}{}", roots.join("; "))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parse::parse;

    #[test]
    fn process_reads_in_order() {
        let d = parse("kind = \"flow\"\ntitle = \"Pipeline\"\n[[items]]\nlabel = \"업로드\"\n[[items]]\nlabel = \"파싱\"\n[[items]]\nlabel = \"색인\"").unwrap();
        assert_eq!(accessible_name(&d), "Pipeline");
        assert_eq!(describe(&d), "Process: 업로드 → 파싱 → 색인.");
    }

    #[test]
    fn untitled_diagram_is_named_by_kind() {
        let d = parse("kind = \"flow\"\nview = \"cycle\"\n[[items]]\nlabel = \"Plan\"\n[[items]]\nlabel = \"Do\"").unwrap();
        assert_eq!(accessible_name(&d), "Cycle diagram");
        assert_eq!(describe(&d), "Cycle: Plan → Do → Plan.");
    }

    #[test]
    fn decision_reads_each_answer_before_where_it_leads() {
        let d = parse("kind = \"hierarchy\"\nview = \"decision\"\n[[nodes]]\nlabel = \"A?\"\n[[nodes]]\nlabel = \"B?\"\nparent = \"A?\"\nanswer = \"yes\"\n[[nodes]]\nlabel = \"False\"\nparent = \"A?\"\nanswer = \"no\"\n[[nodes]]\nlabel = \"True\"\nparent = \"B?\"\nanswer = \"yes\"\n[[nodes]]\nlabel = \"False\"\nparent = \"B?\"\nanswer = \"no\"").unwrap();
        assert_eq!(
            describe(&d),
            "Decision: A? (yes: B? (yes: True, no: False), no: False)."
        );
    }

    #[test]
    fn hierarchy_keeps_a_child_that_names_its_parent_by_label_when_the_parent_has_an_id() {
        let d = parse("kind = \"hierarchy\"\n[[nodes]]\nid = \"r\"\nlabel = \"CEO\"\n[[nodes]]\nlabel = \"CTO\"\nparent = \"CEO\"\n[[nodes]]\nlabel = \"CFO\"\nparent = \"r\"").unwrap();
        assert_eq!(describe(&d), "Hierarchy: CEO (CTO, CFO).");
    }

    #[test]
    fn fields_read_in_order_with_their_lengths() {
        let d = parse("kind = \"fields\"\nword = 16\nfields = [{label=\"Type\",length=8},{label=\"Code\",length=8},{label=\"Data\"}]").unwrap();
        assert_eq!(
            describe(&d),
            "Fields in rows of 16: Type (8), Code (8), Data."
        );
    }

    #[test]
    fn tradeoff_says_that_only_two_go_together() {
        let d = parse("kind = \"venn\"\nview = \"tradeoff\"\nsets = [{label=\"C\"},{label=\"A\"},{label=\"P\"}]\nintersections = [{sets=[\"C\",\"P\"],label=\"HBase\"}]").unwrap();
        assert_eq!(describe(&d), "Two of three: C, A, P; C and P: HBase.");
    }

    #[test]
    fn hierarchy_reads_as_nested_outline() {
        let d = parse("kind = \"hierarchy\"\nview = \"org_chart\"\n[[nodes]]\nlabel = \"CEO\"\n[[nodes]]\nlabel = \"CTO\"\nparent = \"CEO\"\n[[nodes]]\nlabel = \"Platform\"\nparent = \"CTO\"\n[[nodes]]\nlabel = \"CFO\"\nparent = \"CEO\"").unwrap();
        assert_eq!(describe(&d), "Hierarchy: CEO (CTO (Platform), CFO).");
    }

    #[test]
    fn every_valid_spec_example_has_a_description() {
        let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../spec/kinds");
        let Ok(kinds) = std::fs::read_dir(root) else {
            return;
        };
        let mut seen = 0;
        for kind in kinds.flatten() {
            let Ok(files) = std::fs::read_dir(kind.path().join("valid")) else {
                continue;
            };
            for f in files.flatten() {
                let path = f.path();
                if path.extension().and_then(|e| e.to_str()) != Some("toml") {
                    continue;
                }
                let input = std::fs::read_to_string(&path).unwrap();
                let d = parse(&input).unwrap();
                let text = describe(&d);
                assert!(
                    text.len() > 3 && text.ends_with('.'),
                    "{}: {:?}",
                    path.display(),
                    text
                );
                assert!(!accessible_name(&d).is_empty());
                seen += 1;
            }
        }
        assert!(seen > 0 || !std::path::Path::new(root).exists());
    }
}
