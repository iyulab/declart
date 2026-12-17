//! Text equivalents of a diagram — the accessible name and description an SVG carries, and
//! the alternative text a page gives a diagram it shows as an image.
//!
//! The text is written in the language the declaration names with `lang` (`en` or `ko`;
//! English when it names none). The phrasing is fixed per language — the diagram's own
//! labels are never translated — and avoids word endings that change with the label
//! (Korean particles such as 은/는 or 이/가), so any label can stand in any slot.

use crate::model::{
    Diagram, FlowView, HierarchyDiagram, HierarchyNode, HierarchyView, LinkDirection, LinkRelation,
    StackLayer, StateRole, TierView, TimelineWhen, TransitionKind, VennView,
};

/// A language the text equivalent can be written in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    /// English — the default.
    En,
    /// Korean.
    Ko,
}

impl Lang {
    /// The language tags a declaration's `lang` may use, as the primary subtag.
    pub const TAGS: [&'static str; 2] = ["en", "ko"];

    /// The language a BCP 47 tag names, by its primary subtag and ignoring case — `ko`,
    /// `ko-KR` and `KO` are Korean. `None` for a tag this crate has no phrasing for.
    pub fn from_tag(tag: &str) -> Option<Lang> {
        let primary = tag.trim().split(['-', '_']).next().unwrap_or("");
        match primary.to_ascii_lowercase().as_str() {
            "en" => Some(Lang::En),
            "ko" => Some(Lang::Ko),
            _ => None,
        }
    }
}

/// The language `diagram` declares, English when it declares none.
fn lang_of(diagram: &Diagram) -> Lang {
    declared_lang(diagram)
        .and_then(Lang::from_tag)
        .unwrap_or(Lang::En)
}

/// The `lang` tag a declaration carries, as written.
pub(crate) fn declared_lang(diagram: &Diagram) -> Option<&str> {
    match diagram {
        Diagram::Flow(d) => d.lang.as_deref(),
        Diagram::Tier(d) => d.lang.as_deref(),
        Diagram::Hierarchy(d) => d.lang.as_deref(),
        Diagram::Matrix(d) => d.lang.as_deref(),
        Diagram::HubSpoke(d) => d.lang.as_deref(),
        Diagram::Venn(d) => d.lang.as_deref(),
        Diagram::Timeline(d) => d.lang.as_deref(),
        Diagram::Comparison(d) => d.lang.as_deref(),
        Diagram::State(d) => d.lang.as_deref(),
        Diagram::System(d) => d.lang.as_deref(),
        Diagram::Stack(d) => d.lang.as_deref(),
        Diagram::Fields(d) => d.lang.as_deref(),
    }
}

/// A short accessible name for `diagram`: its declared `title`, or its kind and view
/// (`"Process diagram"`) when it has none.
pub fn accessible_name(diagram: &Diagram) -> String {
    if let Some(title) = title(diagram) {
        return title.to_string();
    }
    let ko = lang_of(diagram) == Lang::Ko;
    let (en_kind, ko_name) = match diagram {
        Diagram::Flow(d) => match d.view {
            FlowView::Process => ("Process", "프로세스 다이어그램"),
            FlowView::Cycle => ("Cycle", "순환 다이어그램"),
            FlowView::Funnel => ("Funnel", "깔때기 다이어그램"),
            FlowView::Swimlane => ("Swimlane", "스윔레인 다이어그램"),
        },
        Diagram::Tier(d) => match d.view {
            TierView::Pyramid => ("Pyramid", "피라미드 다이어그램"),
            TierView::Concentric => ("Concentric", "동심원 다이어그램"),
        },
        Diagram::Hierarchy(_) => ("Hierarchy", "계층 구조 다이어그램"),
        Diagram::Matrix(_) => ("Matrix", "매트릭스 다이어그램"),
        Diagram::HubSpoke(_) => ("Hub and spoke", "허브 앤 스포크 다이어그램"),
        Diagram::Venn(d) => match d.view {
            VennView::Overlap => ("Venn", "벤 다이어그램"),
            VennView::Tradeoff => ("Trade-off", "트레이드오프 다이어그램"),
        },
        Diagram::Timeline(_) => ("Timeline", "타임라인 다이어그램"),
        Diagram::Comparison(_) => ("Comparison", "비교표"),
        Diagram::State(_) => ("State", "상태 다이어그램"),
        Diagram::System(_) => ("System", "시스템 다이어그램"),
        Diagram::Stack(_) => ("Stack", "층 구조 다이어그램"),
        Diagram::Fields(_) => ("Fields", "필드 구성 다이어그램"),
    };
    if ko {
        ko_name.to_string()
    } else {
        format!("{en_kind} diagram")
    }
}

/// A one-paragraph text equivalent of `diagram`'s content, in declaration order — the order
/// and structure a reader of the drawing would take in. Use it as alternative text when the
/// SVG is shown as an image (`<img alt>`); the SVG itself carries it as `<desc>`. It is
/// written in the declaration's `lang`.
///
/// ```
/// let d = declart_core::parse("kind = \"flow\"\n[[items]]\nlabel = \"Upload\"\n[[items]]\nlabel = \"Index\"").unwrap();
/// assert_eq!(declart_core::describe(&d), "Process: Upload → Index.");
///
/// let d = declart_core::parse("kind = \"flow\"\nlang = \"ko\"\n[[items]]\nlabel = \"업로드\"\n[[items]]\nlabel = \"색인\"").unwrap();
/// assert_eq!(declart_core::describe(&d), "프로세스: 업로드 → 색인.");
/// ```
pub fn describe(diagram: &Diagram) -> String {
    let lang = lang_of(diagram);
    // The phrase for the language in force: `t(english, korean)`.
    let t = |en: &'static str, ko: &'static str| match lang {
        Lang::En => en,
        Lang::Ko => ko,
    };
    let body = match diagram {
        Diagram::Flow(d) => {
            let labels: Vec<&str> = d.items.iter().map(|i| i.label.as_str()).collect();
            match d.view {
                FlowView::Process => {
                    format!("{}: {}", t("Process", "프로세스"), labels.join(" → "))
                }
                FlowView::Cycle => {
                    let first = labels.first().copied().unwrap_or("");
                    format!("{}: {} → {}", t("Cycle", "순환"), labels.join(" → "), first)
                }
                FlowView::Funnel => format!(
                    "{}: {}",
                    t("Funnel, widest first", "깔때기, 넓은 단계부터"),
                    labels.join(" → ")
                ),
                FlowView::Swimlane => {
                    let steps: Vec<String> = d
                        .items
                        .iter()
                        .map(|i| match &i.actor {
                            Some(actor) => format!("{} ({})", i.label, actor),
                            None => i.label.clone(),
                        })
                        .collect();
                    format!("{}: {}", t("Swimlane", "스윔레인"), steps.join(" → "))
                }
            }
        }
        Diagram::Tier(d) => {
            let labels: Vec<&str> = d.items.iter().map(|i| i.label.as_str()).collect();
            match d.view {
                TierView::Pyramid => format!(
                    "{}: {}",
                    t("Pyramid, top to base", "피라미드, 위에서 아래로"),
                    labels.join(", ")
                ),
                TierView::Concentric => format!(
                    "{}: {}",
                    t(
                        "Concentric rings, core outward",
                        "동심원, 중심에서 바깥으로"
                    ),
                    labels.join(", ")
                ),
            }
        }
        Diagram::Hierarchy(d) => hierarchy(d, lang),
        Diagram::Matrix(d) => {
            let names = match lang {
                Lang::En => ["top left", "top right", "bottom left", "bottom right"],
                Lang::Ko => ["왼쪽 위", "오른쪽 위", "왼쪽 아래", "오른쪽 아래"],
            };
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
            match lang {
                Lang::En => format!(
                    "Matrix of {} by {}: {}",
                    d.x_axis,
                    d.y_axis,
                    quadrants.join("; ")
                ),
                Lang::Ko => format!(
                    "{} × {} 매트릭스: {}",
                    d.x_axis,
                    d.y_axis,
                    quadrants.join("; ")
                ),
            }
        }
        Diagram::HubSpoke(d) => {
            let spokes: Vec<&str> = d.spokes.iter().map(|s| s.label.as_str()).collect();
            match lang {
                Lang::En => format!(
                    "{} at the centre, connected to {}",
                    d.center,
                    spokes.join(", ")
                ),
                Lang::Ko => format!("중심: {}, 연결: {}", d.center, spokes.join(", ")),
            }
        }
        Diagram::Venn(d) => {
            let sets: Vec<&str> = d.sets.iter().map(|s| s.label.as_str()).collect();
            let (lead, and, joined) = match (d.view, lang) {
                (VennView::Overlap, Lang::En) => ("Venn of", " and ", " overlap"),
                (VennView::Overlap, Lang::Ko) => ("벤 다이어그램:", " · ", " 교집합"),
                (VennView::Tradeoff, Lang::En) => ("Two of three:", " and ", ""),
                (VennView::Tradeoff, Lang::Ko) => ("셋 중 둘:", " · ", ""),
            };
            let mut text = format!("{lead} {}", sets.join(", "));
            for i in &d.intersections {
                text.push_str(&format!("; {}{joined}: {}", i.sets.join(and), i.label));
            }
            text
        }
        Diagram::Timeline(d) => {
            let events: Vec<String> = d
                .events
                .iter()
                .map(|e| match (&e.when, lang) {
                    (TimelineWhen::Point(date), _) => format!("{date} {}", e.label),
                    (TimelineWhen::Span { start, end }, Lang::En) => {
                        format!("{start} to {end} {}", e.label)
                    }
                    (TimelineWhen::Span { start, end }, Lang::Ko) => {
                        format!("{start}부터 {end}까지 {}", e.label)
                    }
                })
                .collect();
            format!("{}: {}", t("Timeline", "타임라인"), events.join("; "))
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
                .map(|word| match lang {
                    Lang::En => format!(" in rows of {word}"),
                    Lang::Ko => format!(", 한 줄 길이 {word}"),
                })
                .unwrap_or_default();
            format!("{}{rows}: {}", t("Fields", "필드"), parts.join(", "))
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
                    format!(
                        "{} ({} {})",
                        l.label,
                        t("covers", "대응:"),
                        names.join(", ")
                    )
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
            format!(
                "{}. {}",
                t("Layers from top to bottom", "위에서 아래로 쌓인 층"),
                stacks.join("; ")
            )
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
            let compared = names(d.rows.iter().map(|r| r.label.as_str()).collect());
            let by = names(d.columns.iter().map(|c| c.label.as_str()).collect());
            let rows = rows.join("; ");
            match lang {
                Lang::En => format!("Comparison of {compared} by {by}. {rows}"),
                Lang::Ko => format!("비교표, 행: {compared}, 열: {by}. {rows}"),
            }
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
                "{}: {}",
                t("States", "상태"),
                d.states
                    .iter()
                    .map(|s| match s.role {
                        Some(StateRole::Initial) => {
                            format!("{} ({})", s.label, t("initial", "시작"))
                        }
                        Some(StateRole::Terminal) => {
                            format!("{} ({})", s.label, t("final", "종료"))
                        }
                        None => s.label.clone(),
                    })
                    .collect::<Vec<_>>()
                    .join(", ")
            );
            let transitions: Vec<String> = d
                .transitions
                .iter()
                .map(|t_| {
                    let mut s = format!("{} → {}", label_of(&t_.from), label_of(&t_.to));
                    if let Some(trigger) = &t_.trigger {
                        match lang {
                            Lang::En => s.push_str(&format!(" on {trigger}")),
                            Lang::Ko => s.push_str(&format!(", 계기: {trigger}")),
                        }
                    }
                    if t_.kind == TransitionKind::Exception {
                        s.push_str(t(" (exception)", " (예외)"));
                    }
                    s
                })
                .collect();
            if !transitions.is_empty() {
                text.push_str(&format!(
                    ". {}: {}",
                    t("Transitions", "전이"),
                    transitions.join("; ")
                ));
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
            let mut text = format!("{}: {}", t("System", "시스템"), top.join(", "));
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
                        s.push_str(t(" [indirect]", " [간접]"));
                    }
                    s
                })
                .collect();
            if !links.is_empty() {
                text.push_str(&format!(". {}: {}", t("Links", "연결"), links.join("; ")));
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
fn hierarchy(d: &HierarchyDiagram, lang: Lang) -> String {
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
    let lead = match (&d.view, effect, lang) {
        (HierarchyView::Fishbone, Some(effect), Lang::En) => format!("Causes of {effect}: "),
        (HierarchyView::Fishbone, Some(effect), Lang::Ko) => format!("{effect}의 원인: "),
        (HierarchyView::MindMap, _, Lang::En) => "Mind map: ".to_string(),
        (HierarchyView::MindMap, _, Lang::Ko) => "마인드맵: ".to_string(),
        (HierarchyView::Decision, _, Lang::En) => "Decision: ".to_string(),
        (HierarchyView::Decision, _, Lang::Ko) => "결정 트리: ".to_string(),
        (_, _, Lang::En) => "Hierarchy: ".to_string(),
        (_, _, Lang::Ko) => "계층 구조: ".to_string(),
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
    fn tags_name_a_language_by_their_primary_subtag() {
        assert_eq!(Lang::from_tag("ko"), Some(Lang::Ko));
        assert_eq!(Lang::from_tag("ko-KR"), Some(Lang::Ko));
        assert_eq!(Lang::from_tag("KO_kr"), Some(Lang::Ko));
        assert_eq!(Lang::from_tag("en-US"), Some(Lang::En));
        assert_eq!(Lang::from_tag("ja"), None);
        assert_eq!(Lang::from_tag(""), None);
    }

    #[test]
    fn a_declaration_without_lang_is_english_and_a_korean_one_is_korean() {
        let en = parse("kind = \"matrix\"\nx_axis = \"Effort\"\ny_axis = \"Impact\"\n[[quadrants]]\nlabel = \"A\"\n[[quadrants]]\nlabel = \"B\"\n[[quadrants]]\nlabel = \"C\"\n[[quadrants]]\nlabel = \"D\"\n[[items]]\nlabel = \"x\"\nquadrant = \"top-left\"").unwrap();
        assert_eq!(accessible_name(&en), "Matrix diagram");
        assert_eq!(
            describe(&en),
            "Matrix of Effort by Impact: A (top left): x; B (top right); C (bottom left); D (bottom right)."
        );
        let ko = parse("kind = \"matrix\"\nlang = \"ko-KR\"\nx_axis = \"노력\"\ny_axis = \"효과\"\n[[quadrants]]\nlabel = \"A\"\n[[quadrants]]\nlabel = \"B\"\n[[quadrants]]\nlabel = \"C\"\n[[quadrants]]\nlabel = \"D\"\n[[items]]\nlabel = \"x\"\nquadrant = \"top-left\"").unwrap();
        assert_eq!(accessible_name(&ko), "매트릭스 다이어그램");
        assert_eq!(
            describe(&ko),
            "노력 × 효과 매트릭스: A (왼쪽 위): x; B (오른쪽 위); C (왼쪽 아래); D (오른쪽 아래)."
        );
    }

    #[test]
    fn the_phrasing_of_each_view_is_korean_in_a_korean_diagram() {
        let cases = [
            (
                "kind = \"hierarchy\"\nview = \"decision\"\nnodes = [{label=\"비?\"},{label=\"우산\",parent=\"비?\",answer=\"예\"},{label=\"모자\",parent=\"비?\",answer=\"아니요\"}]",
                "계층 구조 다이어그램",
                "결정 트리: 비? (예: 우산, 아니요: 모자).",
            ),
            (
                "kind = \"venn\"\nview = \"tradeoff\"\nsets = [{label=\"범위\"},{label=\"시간\"},{label=\"비용\"}]\nintersections = [{sets=[\"범위\",\"시간\"],label=\"비싸다\"}]",
                "트레이드오프 다이어그램",
                "셋 중 둘: 범위, 시간, 비용; 범위 · 시간: 비싸다.",
            ),
            (
                "kind = \"venn\"\nsets = [{label=\"가\"},{label=\"나\"}]\nintersections = [{sets=[\"가\",\"나\"],label=\"둘 다\"}]",
                "벤 다이어그램",
                "벤 다이어그램: 가, 나; 가 · 나 교집합: 둘 다.",
            ),
            (
                "kind = \"fields\"\nword = 16\nfields = [{label=\"유형\",length=8},{label=\"코드\",length=8},{label=\"자료\"}]",
                "필드 구성 다이어그램",
                "필드, 한 줄 길이 16: 유형 (8), 코드 (8), 자료.",
            ),
            (
                "kind = \"stack\"\nstacks = [{label=\"가\"},{label=\"나\"}]\nlayers = [{stack=\"가\",label=\"위\"},{stack=\"가\",label=\"아래\"},{stack=\"나\",label=\"하나\",covers=[\"위\",\"아래\"]}]",
                "층 구조 다이어그램",
                "위에서 아래로 쌓인 층. 가: 위, 아래; 나: 하나 (대응: 위, 아래).",
            ),
            (
                "kind = \"timeline\"\nview = \"ordinal\"\nevents = [{date=\"1세대\",label=\"진공관\"},{date=\"2세대\",label=\"트랜지스터\"}]",
                "타임라인 다이어그램",
                "타임라인: 1세대 진공관; 2세대 트랜지스터.",
            ),
        ];
        for (input, name, text) in cases {
            let d = parse(&format!("lang = \"ko\"\n{input}")).unwrap();
            assert_eq!(accessible_name(&d), name);
            assert_eq!(describe(&d), text);
        }
    }

    #[test]
    fn a_declared_title_is_never_translated() {
        let d = parse("kind = \"flow\"\nlang = \"ko\"\ntitle = \"Pipeline\"\n[[items]]\nlabel = \"a\"\n[[items]]\nlabel = \"b\"").unwrap();
        assert_eq!(accessible_name(&d), "Pipeline");
        assert_eq!(describe(&d), "프로세스: a → b.");
    }

    #[test]
    fn a_language_without_phrasing_is_an_error_not_english_under_another_name() {
        let err = parse(
            "kind = \"flow\"
lang = \"ja\"
[[items]]
label = \"a\"",
        )
        .unwrap_err();
        let text = err.to_string();
        assert!(
            text.contains("lang") && text.contains("ja") && text.contains("en, ko"),
            "{text}"
        );
    }

    #[test]
    fn the_svg_carries_the_language_it_was_declared_in() {
        use crate::render::{render, DEFAULT_THEME};
        let ko = parse(
            "kind = \"flow\"
lang = \"ko-KR\"
[[items]]
label = \"가\"
[[items]]
label = \"나\"",
        )
        .unwrap();
        let svg = render(&ko, &DEFAULT_THEME).unwrap();
        assert!(svg.contains(" lang=\"ko-KR\" role=\"img\">"), "{svg}");
        assert!(svg.contains("<title>프로세스 다이어그램</title>"));
        assert!(svg.contains("<desc>프로세스: 가 → 나.</desc>"));
        // Without `lang` the output is what it was before the field existed.
        let en = parse(
            "kind = \"flow\"
[[items]]
label = \"a\"
[[items]]
label = \"b\"",
        )
        .unwrap();
        let svg = render(&en, &DEFAULT_THEME).unwrap();
        assert!(!svg.contains(" lang="), "{svg}");
        assert!(svg.contains("<desc>Process: a → b.</desc>"));
    }

    #[test]
    fn every_valid_spec_example_has_a_description_in_every_language() {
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
                for lang in Lang::TAGS {
                    // `lang` is a top-level key, so it goes before the first table.
                    let declared = format!("lang = \"{lang}\"\n{input}");
                    let d = parse(&declared)
                        .unwrap_or_else(|e| panic!("{} with lang {lang}: {e}", path.display()));
                    let text = describe(&d);
                    assert!(
                        text.len() > 3 && text.ends_with('.'),
                        "{} ({lang}): {:?}",
                        path.display(),
                        text
                    );
                    assert!(!accessible_name(&d).is_empty());
                }
                seen += 1;
            }
        }
        assert!(seen > 0 || !std::path::Path::new(root).exists());
    }
}
