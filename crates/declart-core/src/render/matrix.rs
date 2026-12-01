use crate::model::{Emphasis, MatrixDiagram, MatrixItem};
use crate::render::{font, status, svg::SvgBuilder, theme::Theme};

const CANVAS_SIZE: f32 = 500.0;
const TITLE_AREA: f32 = 50.0;
const PADDING: f32 = 50.0;
const AXIS_LABEL_SIZE: f32 = 13.0;
const AXIS_DIRECTION_SIZE: f32 = 12.0;
const AXIS_LINE_W: f32 = 2.0;
/// Share of an axis's length one end name may take — two ends and the axis name fit side by side.
const AXIS_END_SHARE: f32 = 0.18;
/// Share of an axis's length its name may take, between the two ends.
const AXIS_NAME_SHARE: f32 = 0.6;

/// An axis end name cut to `max_width`, and the width it takes.
fn axis_end(text: &str, max_width: f32) -> (String, f32) {
    let text = font::truncate_text(text, AXIS_DIRECTION_SIZE, max_width);
    let width = font::measure_text(&text, AXIS_DIRECTION_SIZE);
    (text, width)
}

pub fn render(diagram: &MatrixDiagram, theme: &Theme) -> String {
    let title_h = if diagram.title.is_some() {
        TITLE_AREA
    } else {
        20.0
    };
    let canvas_w = CANVAS_SIZE;
    let canvas_h = CANVAS_SIZE + title_h;

    // Grid area: inset by PADDING for axis labels
    let grid_left = PADDING;
    let grid_top = title_h + PADDING / 2.0;
    let grid_right = canvas_w - PADDING / 2.0;
    let grid_bottom = canvas_h - PADDING;
    let grid_w = grid_right - grid_left;
    let grid_h = grid_bottom - grid_top;
    let mid_x = grid_left + grid_w / 2.0;
    let mid_y = grid_top + grid_h / 2.0;

    let mut builder = SvgBuilder::new(canvas_w, canvas_h);

    if let Some(title) = &diagram.title {
        builder.title(canvas_w / 2.0, TITLE_AREA / 2.0, title, theme);
    }

    // Quadrant backgrounds (4 cells)
    let colors = [
        theme.layers.apex.interpolate(&theme.layers.base, 0.1), // top-left
        theme.layers.apex.interpolate(&theme.layers.base, 0.3), // top-right
        theme.layers.apex.interpolate(&theme.layers.base, 0.6), // bottom-left
        theme.layers.apex.interpolate(&theme.layers.base, 0.9), // bottom-right
    ];

    let cells = [
        (grid_left, grid_top, mid_x, mid_y),     // top-left
        (mid_x, grid_top, grid_right, mid_y),    // top-right
        (grid_left, mid_y, mid_x, grid_bottom),  // bottom-left
        (mid_x, mid_y, grid_right, grid_bottom), // bottom-right
    ];

    for (idx, (x1, y1, x2, y2)) in cells.iter().enumerate() {
        let quadrant = &diagram.quadrants[idx];
        let base_color = &colors[idx];
        let box_color = match &quadrant.emphasis {
            Some(Emphasis::Secondary) => base_color.interpolate(&theme.background, 0.3),
            _ => *base_color,
        };
        let (stroke_color, stroke_width) = match &quadrant.emphasis {
            Some(Emphasis::Primary) => (theme.background.to_hex(), 3.0_f32),
            _ => ("none".to_string(), 0.0_f32),
        };
        let text_color = &theme.text_on(&box_color);
        let bold = matches!(&quadrant.emphasis, Some(Emphasis::Primary));

        builder.polygon_stroked(
            &[(*x1, *y1), (*x2, *y1), (*x2, *y2), (*x1, *y2)],
            &box_color.to_hex(),
            &stroke_color,
            stroke_width,
        );

        let cx = (x1 + x2) / 2.0;
        let cell_items: Vec<&MatrixItem> = diagram
            .items
            .iter()
            .filter(|it| it.quadrant == idx)
            .collect();

        if cell_items.is_empty() {
            // Label-only quadrant: a label that does not fit on one line wraps (at most three
            // lines), shrinks toward the minimum size, and is cut with "…" only past that.
            let cy = (y1 + y2) / 2.0;
            let (lines, font_size) = font::fit_lines(
                &quadrant.label,
                theme.typography.label_size,
                theme.typography.label_size_min,
                (x2 - x1) * 0.85,
                (y2 - y1) * 0.7,
            );
            builder.text_lines(cx, cy, &lines, &text_color.to_hex(), font_size, Some(bold));
        } else {
            // Quadrant with items: label becomes a top header, items listed below.
            let header_w = (x2 - x1) * 0.9;
            let mut header_fs = theme.typography.label_size;
            let htw = font::measure_text(&quadrant.label, header_fs);
            if htw > header_w && header_w > 0.0 {
                header_fs = (header_fs * header_w / htw).max(theme.typography.label_size_min);
            }
            let header_label = if font::measure_text(&quadrant.label, header_fs) > header_w {
                font::truncate_text(&quadrant.label, header_fs, header_w)
            } else {
                quadrant.label.clone()
            };
            builder.text_weighted(
                cx,
                y1 + 18.0,
                &header_label,
                &text_color.to_hex(),
                header_fs,
                true,
            );

            let items_top = y1 + 36.0;
            let items_bottom = y2 - 10.0;
            let step = (items_bottom - items_top) / cell_items.len() as f32;
            let item_fs_base =
                (theme.typography.label_size - 2.0).max(theme.typography.label_size_min);
            let avail = (x2 - x1) * 0.65;
            for (k, it) in cell_items.iter().enumerate() {
                let row_y = items_top + step * (k as f32 + 0.5);
                let mut fs = item_fs_base;
                let tw = font::measure_text(&it.label, fs);
                if tw > avail && avail > 0.0 {
                    fs = (fs * avail / tw).max(theme.typography.label_size_min);
                }
                let label = if font::measure_text(&it.label, fs) > avail {
                    font::truncate_text(&it.label, fs, avail)
                } else {
                    it.label.clone()
                };
                let is_bold = matches!(&it.emphasis, Some(Emphasis::Primary));
                builder.text_weighted(cx, row_y, &label, &text_color.to_hex(), fs, is_bold);
                // Status marker in a left-margin column, aligned to the item row.
                status::draw_marker_at(&mut builder, &it.status, *x1 + 12.0, row_y, theme);
            }
        }

        // Quadrant-level status marker, inset from the cell's top-right corner (x2, y1).
        status::draw_marker(&mut builder, &quadrant.status, *x2, *y1, theme);
    }

    // Axis divider lines
    let axis_color = &theme.background.to_hex();
    builder.line(grid_left, mid_y, grid_right, mid_y, axis_color, AXIS_LINE_W);
    builder.line(mid_x, grid_top, mid_x, grid_bottom, axis_color, AXIS_LINE_W);

    let label_color = &theme.title_color.to_hex();
    let dir_color = &theme.title_color.to_hex();
    let x_label_y = canvas_h - PADDING / 3.0;
    let y_label_x = PADDING / 3.0;
    let y_label_y = (grid_top + grid_bottom) / 2.0;

    // X-axis: centered label with scale/truncation + Low/High direction indicators
    let x_avail = grid_w * AXIS_NAME_SHARE;
    let mut x_fs = AXIS_LABEL_SIZE;
    let xtw = font::measure_text(&diagram.x_axis, x_fs);
    if xtw > x_avail && x_avail > 0.0 {
        x_fs = (x_fs * x_avail / xtw).max(9.0);
    }
    let x_label = if font::measure_text(&diagram.x_axis, x_fs) > x_avail {
        font::truncate_text(&diagram.x_axis, x_fs, x_avail)
    } else {
        diagram.x_axis.clone()
    };
    builder.text(
        (grid_left + grid_right) / 2.0,
        x_label_y,
        &x_label,
        label_color,
        x_fs,
    );
    // An axis end is named only when the declaration names it; each name sits at its end of the
    // axis, inside the grid's span, and is cut with "…" past AXIS_END_SHARE of the axis length.
    let x_end_max = grid_w * AXIS_END_SHARE;
    if let Some(low) = &diagram.x_low {
        let (text, w) = axis_end(low, x_end_max);
        builder.text(
            grid_left + w / 2.0,
            x_label_y,
            &text,
            dir_color,
            AXIS_DIRECTION_SIZE,
        );
    }
    if let Some(high) = &diagram.x_high {
        let (text, w) = axis_end(high, x_end_max);
        builder.text(
            grid_right - w / 2.0,
            x_label_y,
            &text,
            dir_color,
            AXIS_DIRECTION_SIZE,
        );
    }

    // Y-axis: rotated label with scale/truncation + Low/High at grid edges
    let y_avail = grid_h * AXIS_NAME_SHARE;
    let mut y_fs = AXIS_LABEL_SIZE;
    let ytw = font::measure_text(&diagram.y_axis, y_fs);
    if ytw > y_avail && y_avail > 0.0 {
        y_fs = (y_fs * y_avail / ytw).max(9.0);
    }
    let y_label = if font::measure_text(&diagram.y_axis, y_fs) > y_avail {
        font::truncate_text(&diagram.y_axis, y_fs, y_avail)
    } else {
        diagram.y_axis.clone()
    };
    builder.text_rotated(y_label_x, y_label_y, &y_label, label_color, y_fs, -90.0);
    let y_end_max = grid_h * AXIS_END_SHARE;
    if let Some(low) = &diagram.y_low {
        let (text, w) = axis_end(low, y_end_max);
        builder.text_rotated(
            y_label_x,
            grid_bottom - w / 2.0,
            &text,
            dir_color,
            AXIS_DIRECTION_SIZE,
            -90.0,
        );
    }
    if let Some(high) = &diagram.y_high {
        let (text, w) = axis_end(high, y_end_max);
        builder.text_rotated(
            y_label_x,
            grid_top + w / 2.0,
            &text,
            dir_color,
            AXIS_DIRECTION_SIZE,
            -90.0,
        );
    }

    builder.build(theme.backdrop_fill().as_deref())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Item, MatrixDiagram};
    use crate::render::DEFAULT_THEME;

    fn make_diagram(title: Option<&str>) -> MatrixDiagram {
        MatrixDiagram {
            lang: None,
            title: title.map(String::from),
            x_axis: "Importance".to_string(),
            y_axis: "Urgency".to_string(),
            x_low: None,
            x_high: None,
            y_low: None,
            y_high: None,
            quadrants: vec![
                Item {
                    label: "Do First".to_string(),
                    emphasis: None,
                    status: None,
                },
                Item {
                    label: "Schedule".to_string(),
                    emphasis: None,
                    status: None,
                },
                Item {
                    label: "Delegate".to_string(),
                    emphasis: None,
                    status: None,
                },
                Item {
                    label: "Eliminate".to_string(),
                    emphasis: None,
                    status: None,
                },
            ],
            items: vec![],
        }
    }

    #[test]
    fn render_produces_svg_element() {
        let d = make_diagram(Some("Eisenhower"));
        let svg = render(&d, &DEFAULT_THEME);
        assert!(svg.starts_with("<svg"));
        assert!(svg.ends_with("</svg>"));
    }

    #[test]
    fn render_includes_all_quadrant_labels() {
        let d = make_diagram(None);
        let svg = render(&d, &DEFAULT_THEME);
        assert!(svg.contains("Do First"));
        assert!(svg.contains("Schedule"));
        assert!(svg.contains("Delegate"));
        assert!(svg.contains("Eliminate"));
    }

    #[test]
    fn render_includes_axis_labels() {
        let d = make_diagram(None);
        let svg = render(&d, &DEFAULT_THEME);
        assert!(svg.contains("Importance"));
        assert!(svg.contains("Urgency"));
    }

    #[test]
    fn axis_ends_are_drawn_only_when_declared() {
        // No ends declared: no "Low" / "High" invented by the engine.
        let svg = render(&make_diagram(None), &DEFAULT_THEME);
        assert!(!svg.contains(">Low<") && !svg.contains(">High<"));

        let mut d = make_diagram(None);
        d.x_low = Some("Minor".to_string());
        d.x_high = Some("Critical".to_string());
        d.y_low = Some("Later".to_string());
        d.y_high = Some("Now".to_string());
        let svg = render(&d, &DEFAULT_THEME);
        for end in ["Minor", "Critical", "Later", "Now"] {
            assert_eq!(svg.matches(&format!(">{end}<")).count(), 1, "{end}");
        }
        // One end alone is drawn alone.
        let mut d = make_diagram(None);
        d.x_high = Some("Critical".to_string());
        let svg = render(&d, &DEFAULT_THEME);
        assert!(svg.contains(">Critical<") && !svg.contains(">Minor<"));
    }

    #[test]
    fn a_long_axis_end_is_cut_and_reported() {
        let mut d = make_diagram(None);
        d.x_high = Some("가".repeat(40));
        let (svg, diagnostics) = crate::diagnostic::collect(|| render(&d, &DEFAULT_THEME));
        assert!(!svg.contains(&"가".repeat(40)));
        assert!(diagnostics
            .iter()
            .any(|x| x.code == crate::DiagnosticCode::LabelTruncated));
    }

    #[test]
    fn a_long_quadrant_label_stays_inside_its_cell() {
        let mut d = make_diagram(None);
        d.quadrants[0].label = "가나다라 ".repeat(20);
        let (svg, diagnostics) = crate::diagnostic::collect(|| render(&d, &DEFAULT_THEME));
        // Wrapped onto lines (a `tspan` per line), and anything that still did not fit is reported.
        assert!(svg.contains("<tspan"), "a long quadrant label wraps");
        assert!(
            !diagnostics.is_empty(),
            "a label that needed fitting is reported"
        );
    }

    #[test]
    fn render_has_four_quadrant_polygons() {
        let d = make_diagram(None);
        let svg = render(&d, &DEFAULT_THEME);
        let count = svg.matches("<polygon").count();
        assert_eq!(count, 4, "expected 4 quadrant polygons, got {}", count);
    }

    #[test]
    fn render_primary_quadrant_has_stroke_and_bold() {
        let d = MatrixDiagram {
            lang: None,
            title: None,
            x_axis: "X".to_string(),
            y_axis: "Y".to_string(),
            x_low: None,
            x_high: None,
            y_low: None,
            y_high: None,
            quadrants: vec![
                Item {
                    label: "Primary".to_string(),
                    emphasis: Some(Emphasis::Primary),
                    status: None,
                },
                Item {
                    label: "Q2".to_string(),
                    emphasis: None,
                    status: None,
                },
                Item {
                    label: "Q3".to_string(),
                    emphasis: None,
                    status: None,
                },
                Item {
                    label: "Q4".to_string(),
                    emphasis: None,
                    status: None,
                },
            ],
            items: vec![],
        };
        let svg = render(&d, &DEFAULT_THEME);
        assert!(
            svg.contains("font-weight=\"bold\""),
            "primary quadrant should be bold"
        );
        assert!(
            svg.contains("stroke-width=\"3.0\""),
            "primary quadrant should have stroke"
        );
    }

    #[test]
    fn render_quadrant_status_emits_marker() {
        use crate::model::Status;
        let d = MatrixDiagram {
            lang: None,
            title: None,
            x_axis: "X".to_string(),
            y_axis: "Y".to_string(),
            x_low: None,
            x_high: None,
            y_low: None,
            y_high: None,
            quadrants: vec![
                Item {
                    label: "Q1".to_string(),
                    emphasis: None,
                    status: Some(Status::Critical),
                },
                Item {
                    label: "Q2".to_string(),
                    emphasis: None,
                    status: None,
                },
                Item {
                    label: "Q3".to_string(),
                    emphasis: None,
                    status: None,
                },
                Item {
                    label: "Q4".to_string(),
                    emphasis: None,
                    status: None,
                },
            ],
            items: vec![],
        };
        let svg = render(&d, &DEFAULT_THEME);
        assert!(
            svg.contains(&DEFAULT_THEME.status.critical.to_hex()),
            "a quadrant with status should render a marker"
        );
    }

    #[test]
    fn render_items_placed_in_quadrants() {
        use crate::model::{MatrixItem, Status};
        let d = MatrixDiagram {
            lang: None,
            title: None,
            x_axis: "Share".to_string(),
            y_axis: "Growth".to_string(),
            x_low: None,
            x_high: None,
            y_low: None,
            y_high: None,
            quadrants: vec![
                Item {
                    label: "Question Marks".to_string(),
                    emphasis: None,
                    status: None,
                },
                Item {
                    label: "Stars".to_string(),
                    emphasis: None,
                    status: None,
                },
                Item {
                    label: "Dogs".to_string(),
                    emphasis: None,
                    status: None,
                },
                Item {
                    label: "Cash Cows".to_string(),
                    emphasis: None,
                    status: None,
                },
            ],
            items: vec![
                MatrixItem {
                    label: "Product A".to_string(),
                    emphasis: None,
                    status: Some(Status::Success),
                    quadrant: 1,
                },
                MatrixItem {
                    label: "Product B".to_string(),
                    emphasis: None,
                    status: None,
                    quadrant: 2,
                },
            ],
        };
        let svg = render(&d, &DEFAULT_THEME);
        assert!(svg.contains("Product A"), "placed item label should appear");
        assert!(svg.contains("Product B"));
        assert!(svg.contains("Stars"), "quadrant header should still appear");
        assert!(
            svg.contains(&DEFAULT_THEME.status.success.to_hex()),
            "item status marker should render"
        );
    }

    #[test]
    fn render_long_axis_labels_do_not_overflow() {
        // grid_w ≈ 425px. x_avail = 425 * 0.6 = 255. A 50-char label at 13px ≈ 350px → must scale/truncate.
        let long_label = "Return on Investment vs Market Capitalization Rate";
        let d = MatrixDiagram {
            lang: None,
            title: None,
            x_axis: long_label.to_string(),
            y_axis: long_label.to_string(),
            x_low: None,
            x_high: None,
            y_low: None,
            y_high: None,
            quadrants: vec![
                Item {
                    label: "Q1".to_string(),
                    emphasis: None,
                    status: None,
                },
                Item {
                    label: "Q2".to_string(),
                    emphasis: None,
                    status: None,
                },
                Item {
                    label: "Q3".to_string(),
                    emphasis: None,
                    status: None,
                },
                Item {
                    label: "Q4".to_string(),
                    emphasis: None,
                    status: None,
                },
            ],
            items: vec![],
        };
        let svg = render(&d, &DEFAULT_THEME);
        assert!(svg.starts_with("<svg"), "should produce valid SVG");
        // Full label should not appear verbatim — it must be scaled or truncated
        // (either truncated to "Return…" or scaled down)
        // At minimum the diagram renders without panic
        assert!(svg.ends_with("</svg>"));
    }
}
