use crate::model::FishboneDiagram;
use crate::render::frame::{Bounds, Frame};
use crate::render::{font, svg::SvgBuilder, theme::Theme};

const SPINE_TAIL: f32 = 30.0; // spine drawn beyond the first and last branch
const BRANCH_REACH_MIN: f32 = 80.0; // vertical reach of a branch, to the middle of its cause box
const BRANCH_LEAN: f32 = 0.6; // how far a branch leans back for each pixel it rises
const BRANCH_STEP_MIN: f32 = 90.0; // distance between two neighbouring branches on the spine
const BRANCH_GAP: f32 = 16.0; // clearance between two branches on the same side
const EFFECT_BOX_W: f32 = 150.0;
const EFFECT_BOX_H: f32 = 56.0;
const CAUSE_BOX_W: f32 = 110.0;
const CAUSE_BOX_H: f32 = 40.0;
const LABEL_INSET: f32 = 2.0; // space kept above and below the lines of a label in a box
const ITEM_LABEL_W: f32 = 120.0; // widest line of a contributing cause
const ITEM_LINES: f32 = 2.0;
const ITEM_GAP: f32 = 8.0; // space between a contributing cause's line and the next label
const ITEM_TEXT_GAP: f32 = 3.0; // space between a label and the line under it
const SPINE_LINE_W: f32 = 3.0;
const BRANCH_LINE_W: f32 = 2.0;
const ARROW_HEAD_LEN: f32 = 14.0;
const ARROW_HEAD_SIZE: f32 = 10.0;

/// A contributing cause: a label on a line that runs back from its branch.
struct Twig {
    lines: Vec<String>,
    font_size: f32,
    width: f32,
    height: f32,
    /// Height of its line above (or below) the spine.
    rise: f32,
}

impl Twig {
    /// The branch leans back as it rises, so above the spine it also leans over the label, which
    /// has to start that much further back; below the spine it leans away.
    fn clearance(&self, above: bool) -> f32 {
        let lean = if above {
            BRANCH_LEAN * (self.height + ITEM_TEXT_GAP)
        } else {
            0.0
        };
        lean + 6.0
    }

    fn length(&self, above: bool) -> f32 {
        self.clearance(above) + self.width
    }
}

/// The contributing causes of one branch, from the spine outwards, and the height they take.
fn layout_twigs(labels: &[crate::model::Item], above: bool, theme: &Theme) -> (Vec<Twig>, f32) {
    let label_size = theme.typography.label_size;
    let mut used = 0.0;
    let twigs = labels
        .iter()
        .map(|item| {
            let (lines, font_size) = font::fit_lines(
                &item.label,
                label_size,
                theme.typography.label_size_min,
                ITEM_LABEL_W,
                ITEM_LINES * label_size * font::LINE_HEIGHT + 0.1,
            );
            let width = lines
                .iter()
                .map(|l| font::measure_text(l, font_size))
                .fold(0.0, f32::max);
            let height = lines.len() as f32 * font_size * font::LINE_HEIGHT;
            // A label stands on its line, so above the spine it is outside the line and below the
            // spine it is inside.
            let rise = if above {
                used + ITEM_GAP
            } else {
                used + ITEM_GAP + height + ITEM_TEXT_GAP
            };
            used += ITEM_GAP + height + ITEM_TEXT_GAP;
            Twig {
                lines,
                font_size,
                width,
                height,
                rise,
            }
        })
        .collect();
    (twigs, used)
}

pub fn render(diagram: &FishboneDiagram, theme: &Theme) -> String {
    let is_above = |i: usize| i.is_multiple_of(2);

    let mut branches = Vec::new();
    let mut reach = [BRANCH_REACH_MIN; 2]; // below, above
    let mut step = BRANCH_STEP_MIN;
    for (i, cause) in diagram.causes.iter().enumerate() {
        let above = is_above(i);
        let (twigs, used) = layout_twigs(&cause.items, above, theme);
        let side = &mut reach[usize::from(above)];
        *side = side.max(used + ITEM_GAP + CAUSE_BOX_H / 2.0);
        // Branches alternate sides, so two neighbours on one side are two steps apart.
        let longest = twigs
            .iter()
            .map(|t| t.length(above))
            .fold(CAUSE_BOX_W, f32::max);
        step = step.max((longest + BRANCH_GAP) / 2.0);
        branches.push(twigs);
    }

    // Laid out with the spine at y = 0 and the first branch at x = 0.
    let foot_x = |i: usize| i as f32 * step;
    let head = |i: usize| {
        let above = is_above(i);
        let rise = reach[usize::from(above)];
        let y = if above { -rise } else { rise };
        (foot_x(i) - rise * BRANCH_LEAN, y)
    };
    let mut content = Bounds::empty();
    for (i, twigs) in branches.iter().enumerate() {
        content.add_centered(head(i), CAUSE_BOX_W, CAUSE_BOX_H);
        for twig in twigs {
            let x = foot_x(i) - twig.rise * BRANCH_LEAN;
            content.add(x - twig.length(is_above(i)), 0.0, x, 0.0);
        }
    }
    let spine_left = content.x0.min(-SPINE_TAIL);
    let effect_x = foot_x(branches.len() - 1) + SPINE_TAIL + ARROW_HEAD_LEN;
    content.add(
        spine_left,
        -EFFECT_BOX_H / 2.0,
        effect_x + EFFECT_BOX_W,
        EFFECT_BOX_H / 2.0,
    );
    let frame = Frame::around(content, diagram.title.as_deref(), theme);
    let (dx, spine_y) = (frame.dx, frame.dy);

    let mut builder = SvgBuilder::new(frame.width, frame.height);

    if let Some(title) = &diagram.title {
        builder.title(frame.width / 2.0, Frame::TITLE_Y, title, theme);
    }

    // Draw main spine (ends just before the arrowhead)
    let effect_x = effect_x + dx;
    builder.line(
        spine_left + dx,
        spine_y,
        effect_x - ARROW_HEAD_LEN,
        spine_y,
        &theme.layers.apex.to_hex(),
        SPINE_LINE_W,
    );
    // Arrowhead pointing right into the effect box (fish head)
    builder.polygon(
        &[
            (effect_x - ARROW_HEAD_LEN, spine_y - ARROW_HEAD_SIZE),
            (effect_x, spine_y),
            (effect_x - ARROW_HEAD_LEN, spine_y + ARROW_HEAD_SIZE),
        ],
        &theme.layers.apex.to_hex(),
        "none",
    );

    let draw_box = |builder: &mut SvgBuilder,
                    (cx, cy): (f32, f32),
                    (w, h): (f32, f32),
                    fill: &crate::render::theme::Color,
                    label: &str| {
        let (x, y) = (cx - w / 2.0, cy - h / 2.0);
        builder.polygon(
            &[(x, y), (x + w, y), (x + w, y + h), (x, y + h)],
            &fill.to_hex(),
            "none",
        );
        let (lines, size) = font::fit_lines(
            label,
            theme.typography.label_size,
            theme.typography.label_size_min,
            w * 0.85,
            h - 2.0 * LABEL_INSET,
        );
        builder.text_lines(cx, cy, &lines, &theme.text_on(fill).to_hex(), size, None);
    };

    draw_box(
        &mut builder,
        (effect_x + EFFECT_BOX_W / 2.0, spine_y),
        (EFFECT_BOX_W, EFFECT_BOX_H),
        &theme.layers.apex,
        &diagram.effect,
    );

    let cause_color = theme.layers.apex.interpolate(&theme.layers.base, 0.35);
    let twig_color = theme.line_on_surface(theme.layers.apex.interpolate(&theme.layers.base, 0.65));

    for (i, (cause, twigs)) in diagram.causes.iter().zip(&branches).enumerate() {
        let above = is_above(i);
        let foot = foot_x(i) + dx;
        let (head_x, head_y) = (head(i).0 + dx, head(i).1 + spine_y);
        builder.line(
            foot,
            spine_y,
            head_x,
            head_y,
            &theme.layers.apex.to_hex(),
            BRANCH_LINE_W,
        );
        draw_box(
            &mut builder,
            (head_x, head_y),
            (CAUSE_BOX_W, CAUSE_BOX_H),
            &cause_color,
            &cause.label,
        );

        for twig in twigs {
            let x = foot - twig.rise * BRANCH_LEAN;
            let y = spine_y + if above { -twig.rise } else { twig.rise };
            let end = x - twig.length(above);
            builder.line(x, y, end, y, &twig_color.to_hex(), 1.5);
            builder.text_lines(
                end + twig.width / 2.0,
                y - ITEM_TEXT_GAP - twig.height / 2.0,
                &twig.lines,
                &theme.title_color.to_hex(),
                twig.font_size,
                None,
            );
        }
    }

    builder.build(theme.backdrop_fill().as_deref())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{FishboneCause, FishboneDiagram, Item};
    use crate::render::DEFAULT_THEME;

    fn make_diagram(n_causes: usize, with_items: bool) -> FishboneDiagram {
        FishboneDiagram {
            title: Some("Test".to_string()),
            effect: "Effect".to_string(),
            causes: (0..n_causes)
                .map(|i| FishboneCause {
                    label: format!("Cause {}", i + 1),
                    items: if with_items && i == 0 {
                        vec![Item {
                            label: "Sub 1".to_string(),
                            emphasis: None,
                            status: None,
                        }]
                    } else {
                        vec![]
                    },
                })
                .collect(),
        }
    }

    #[test]
    fn render_produces_svg_element() {
        let d = make_diagram(4, false);
        let svg = render(&d, &DEFAULT_THEME);
        assert!(svg.starts_with("<svg"));
        assert!(svg.ends_with("</svg>"));
    }

    #[test]
    fn render_includes_effect_and_causes() {
        let d = make_diagram(4, false);
        let svg = render(&d, &DEFAULT_THEME);
        assert!(svg.contains("Effect"));
        assert!(svg.contains("Cause 1"));
        assert!(svg.contains("Cause 4"));
    }

    #[test]
    fn render_includes_sub_items() {
        let d = make_diagram(2, true);
        let svg = render(&d, &DEFAULT_THEME);
        assert!(svg.contains("Sub 1"));
    }

    #[test]
    fn render_has_effect_box_and_arrowhead() {
        let d = make_diagram(2, false);
        let svg = render(&d, &DEFAULT_THEME);
        // 1 arrowhead (triangle) + 1 effect box + 2 cause boxes = 4 polygons minimum
        let polygon_count = svg.matches("<polygon").count();
        assert!(
            polygon_count >= 4,
            "expected at least 4 polygons (arrowhead + effect box + cause boxes)"
        );
    }

    #[test]
    fn render_arrowhead_is_triangle() {
        let d = make_diagram(2, false);
        let svg = render(&d, &DEFAULT_THEME);
        // At least one polygon has 3 points (the arrowhead triangle)
        let has_triangle = svg.split("<polygon").skip(1).any(|chunk| {
            if let Some(start) = chunk.find("points=\"") {
                let rest = &chunk[start + 8..];
                if let Some(end) = rest.find('"') {
                    return rest[..end].split_whitespace().count() == 3;
                }
            }
            false
        });
        assert!(has_triangle, "should have a triangular arrowhead polygon");
    }
}
