use crate::model::{Emphasis, StackDiagram, StackLayer};
use crate::render::{
    font,
    frame::{Bounds, Frame},
    svg::SvgBuilder,
    theme::Theme,
};

/// A stack is as wide as its longest label on one line, between these two widths.
const MIN_STACK_W: f32 = 140.0;
const MAX_STACK_W: f32 = 240.0;
const STACK_GAP: f32 = 28.0;
/// Space between two layers of a stack.
const LAYER_GAP: f32 = 4.0;
const PAD_X: f32 = 12.0;
const PAD_Y: f32 = 12.0;
const MAX_LINES: f32 = 3.0;
const HEADER_GAP: f32 = 10.0;
/// How much wider than the measured regular weight a bold text is drawn, at most.
const BOLD: f32 = 1.1;
const CORNER: u32 = 4;
/// The outline of a primary layer, drawn inside its edge.
const RING_INSET: f32 = 4.0;
const RING_W: f32 = 2.0;

/// The rows each layer takes, of `total`: the first one and how many. A layer that covers others
/// takes theirs; the rest take one each, the last of a stack on the bottom row.
fn rows_of(diagram: &StackDiagram, total: usize) -> Vec<Vec<(usize, usize)>> {
    let first_top = total - diagram.stacks[0].layers.len();
    diagram
        .stacks
        .iter()
        .map(|stack| {
            stack
                .layers
                .iter()
                .enumerate()
                .map(|(i, layer)| match &layer.covers {
                    Some(covered) => (first_top + covered.start, covered.len()),
                    None => (total - stack.layers.len() + i, 1),
                })
                .collect()
        })
        .collect()
}

pub fn render(diagram: &StackDiagram, theme: &Theme) -> String {
    let label_size = theme.typography.label_size;
    let line_h = label_size * font::LINE_HEIGHT;
    let primary = |layer: &StackLayer| matches!(layer.emphasis, Some(Emphasis::Primary));
    let weight = |bold: bool| if bold { BOLD } else { 1.0 };

    // ---- layout ----
    let natural =
        |text: &str, bold: bool| font::measure_text(text, label_size) * weight(bold) + 2.0 * PAD_X;
    let widths: Vec<f32> = diagram
        .stacks
        .iter()
        .map(|stack| {
            stack
                .layers
                .iter()
                .map(|l| natural(&l.label, primary(l)))
                .fold(natural(&stack.label, true).max(MIN_STACK_W), f32::max)
                .min(MAX_STACK_W)
        })
        .collect();
    let fit = |text: &str, width: f32, bold: bool| {
        font::fit_lines(
            text,
            label_size,
            theme.typography.label_size_min,
            // A hair more than was measured, so a text the stack was sized for is not wrapped.
            (width - 2.0 * PAD_X) / weight(bold) + 0.1,
            MAX_LINES * line_h + 0.1,
        )
    };
    let text_h =
        |fitted: &(Vec<String>, f32)| fitted.0.len().max(1) as f32 * fitted.1 * font::LINE_HEIGHT;

    // A stack whose layers cover others is as tall as what it covers, never taller.
    let total = diagram
        .stacks
        .iter()
        .filter(|s| s.layers.iter().all(|l| l.covers.is_none()))
        .map(|s| s.layers.len())
        .max()
        .unwrap_or(0);
    let rows = rows_of(diagram, total);
    let headers: Vec<(Vec<String>, f32)> = diagram
        .stacks
        .iter()
        .zip(&widths)
        .map(|(s, w)| fit(&s.label, *w, true))
        .collect();
    let header_h = headers.iter().map(text_h).fold(0.0, f32::max);
    let labels: Vec<Vec<(Vec<String>, f32)>> = diagram
        .stacks
        .iter()
        .zip(&widths)
        .map(|(s, w)| {
            s.layers
                .iter()
                .map(|l| fit(&l.label, *w, primary(l)))
                .collect()
        })
        .collect();
    // Every row has the same height, enough for each label in the rows its layer takes.
    let row_h = labels
        .iter()
        .flatten()
        .zip(rows.iter().flatten())
        .map(|(label, (_, n))| (text_h(label) + 2.0 * PAD_Y + LAYER_GAP) / *n as f32)
        .fold(line_h + 2.0 * PAD_Y + LAYER_GAP, f32::max);

    let all_w = widths.iter().sum::<f32>() + STACK_GAP * (widths.len() - 1) as f32;
    let layers_top = header_h + HEADER_GAP;
    let mut content = Bounds::empty();
    content.add(
        0.0,
        0.0,
        all_w,
        layers_top + total as f32 * row_h - LAYER_GAP,
    );
    let frame = Frame::around(content, diagram.title.as_deref(), theme);

    // ---- drawing ----
    let mut svg = SvgBuilder::new(frame.width, frame.height);
    if let Some(title) = &diagram.title {
        svg.title(frame.width / 2.0, Frame::TITLE_Y, title, theme);
    }
    let mut x = frame.dx;
    for (si, stack) in diagram.stacks.iter().enumerate() {
        let w = widths[si];
        let (lines, size) = &headers[si];
        svg.text_lines(
            x + w / 2.0,
            frame.dy + header_h / 2.0,
            lines,
            &theme.title_color.to_hex(),
            *size,
            Some(true),
        );
        for (li, layer) in stack.layers.iter().enumerate() {
            let (row, n) = rows[si][li];
            let y = frame.dy + layers_top + row as f32 * row_h;
            let h = n as f32 * row_h - LAYER_GAP;
            // The color goes by height, so a row reads across the stacks.
            let middle = row as f32 + (n as f32 - 1.0) / 2.0;
            let t = middle / (total as f32 - 1.0).max(1.0);
            let color = theme.layers.apex.interpolate(&theme.layers.base, t);
            let color = match layer.emphasis {
                Some(Emphasis::Secondary) => color.interpolate(&theme.background, 0.5),
                _ => color,
            };
            let on = theme.text_on(&color).to_hex();
            svg.rect_rounded(x, y, w, h, CORNER, &color.to_hex(), "none", 0.0);
            if primary(layer) {
                svg.rect_rounded(
                    x + RING_INSET,
                    y + RING_INSET,
                    w - 2.0 * RING_INSET,
                    h - 2.0 * RING_INSET,
                    CORNER / 2,
                    "none",
                    &on,
                    RING_W,
                );
            }
            let (lines, size) = &labels[si][li];
            svg.text_lines(
                x + w / 2.0,
                y + h / 2.0,
                lines,
                &on,
                *size,
                Some(primary(layer)),
            );
        }
        x += w + STACK_GAP;
    }
    svg.build(theme.backdrop_fill().as_deref())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::DEFAULT_THEME;

    fn stack(body: &str) -> StackDiagram {
        match crate::parse(&format!("kind = \"stack\"\n{body}")).unwrap() {
            crate::Diagram::Stack(d) => d,
            _ => panic!("expected Stack"),
        }
    }

    /// The (y, height) of every layer, in drawing order.
    fn boxes(svg: &str) -> Vec<(f32, f32)> {
        let attr = |tag: &str, name: &str| -> f32 {
            let value = tag.split(&format!(" {name}=\"")).nth(1).unwrap();
            value.split('"').next().unwrap().parse().unwrap()
        };
        svg.split("<rect")
            .skip(1)
            .filter(|tag| tag.contains(" rx="))
            .map(|tag| (attr(tag, "y"), attr(tag, "height")))
            .collect()
    }

    #[track_caller]
    fn near(a: f32, b: f32) {
        assert!((a - b).abs() < 0.2, "{a} {b}");
    }

    #[test]
    fn a_layer_is_level_with_the_layers_it_covers() {
        let d = stack(
            r#"
stacks = [{ label = "A" }, { label = "B" }]
layers = [
  { stack = "A", label = "a1" }, { stack = "A", label = "a2" }, { stack = "A", label = "a3" },
  { stack = "B", label = "b1", covers = ["a1", "a2"] }, { stack = "B", label = "b2", covers = ["a3"] },
]
"#,
        );
        let b = boxes(&render(&d, &DEFAULT_THEME));
        assert_eq!(b.len(), 5);
        near(b[3].0, b[0].0);
        near(b[3].0 + b[3].1, b[1].0 + b[1].1);
        near(b[4].0, b[2].0);
        near(b[4].1, b[2].1);
    }

    #[test]
    fn without_covers_the_layers_are_equal_and_stand_on_one_floor() {
        let d = stack(
            r#"
stacks = [{ label = "A" }, { label = "B" }]
layers = [{ stack = "A", label = "a" }, { stack = "B", label = "b1" }, { stack = "B", label = "b2" }]
"#,
        );
        let b = boxes(&render(&d, &DEFAULT_THEME));
        assert_eq!(b.len(), 3);
        near(b[0].1, b[1].1);
        near(b[0].0, b[2].0);
    }
}
