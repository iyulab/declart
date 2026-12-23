//! `hierarchy` · `decision`: questions on the left, the answers on the branches, the conclusions
//! where a branch ends.

use crate::model::HierarchyDiagram;
use crate::render::{
    font,
    frame::{Bounds, Frame},
    svg::SvgBuilder,
    theme::Theme,
};

/// The boxes of one column are as wide as their longest label on one line, between these widths.
const MIN_BOX_W: f32 = 96.0;
const MAX_BOX_W: f32 = 190.0;
const PAD_X: f32 = 12.0;
const PAD_Y: f32 = 9.0;
const MAX_LINES: f32 = 3.0;
/// Space between two rows of boxes.
const ROW_GAP: f32 = 16.0;
/// Widest an answer is set before it wraps, and the lines it may take.
const MAX_ANSWER_W: f32 = 110.0;
const ANSWER_LINES: f32 = 2.0;
/// A branch: out of the question, along the trunk, then this much line on each side of the answer.
const TRUNK: f32 = 18.0;
const LEAD: f32 = 12.0;
const ANSWER_PAD: f32 = 5.0;
const LINE_W: f32 = 1.5;
/// A conclusion has round ends and a question square ones, so color is not all that tells them apart.
const QUESTION_CORNER: u32 = 3;

type Fitted = (Vec<String>, f32);

fn text_h((lines, size): &Fitted) -> f32 {
    lines.len().max(1) as f32 * size * font::LINE_HEIGHT
}

fn text_w((lines, size): &Fitted) -> f32 {
    lines
        .iter()
        .map(|l| font::measure_text(l, *size))
        .fold(0.0, f32::max)
}

/// The vertical centre of every node: conclusions one below the other, a question in the middle of
/// what it leads to. `row_h` is the height each node needs.
fn centres(children: &[Vec<usize>], row_h: &[f32], root: usize) -> Vec<f32> {
    fn place(i: usize, children: &[Vec<usize>], row_h: &[f32], y: &mut [f32], next: &mut f32) {
        if children[i].is_empty() {
            y[i] = *next + row_h[i] / 2.0;
            *next += row_h[i] + ROW_GAP;
            return;
        }
        let top = *next;
        for &c in &children[i] {
            place(c, children, row_h, y, next);
        }
        let (first, last) = (children[i][0], children[i][children[i].len() - 1]);
        y[i] = (y[first] + y[last]) / 2.0;
        // A question taller than everything it leads to still keeps clear of the rows around it.
        let over = (top + row_h[i] / 2.0 - y[i]).max(0.0);
        if over > 0.0 {
            shift(i, children, y, over);
        }
        *next = (*next + over).max(y[i] + row_h[i] / 2.0 + ROW_GAP);
    }
    fn shift(i: usize, children: &[Vec<usize>], y: &mut [f32], by: f32) {
        y[i] += by;
        for &c in &children[i] {
            shift(c, children, y, by);
        }
    }
    let mut y = vec![0.0; children.len()];
    place(root, children, row_h, &mut y, &mut 0.0);
    y
}

pub fn render(diagram: &HierarchyDiagram, theme: &Theme) -> String {
    let nodes = &diagram.nodes;
    let children = diagram.children();
    let Some(root) = nodes.iter().position(|n| n.parent.is_none()) else {
        return SvgBuilder::new(400.0, 200.0).build(theme.backdrop_fill().as_deref());
    };
    let label_size = theme.typography.label_size;
    let min_size = theme.typography.label_size_min;
    let line_h = label_size * font::LINE_HEIGHT;

    // ---- layout ----
    let mut columns: Vec<Vec<usize>> = vec![vec![root]];
    loop {
        let next: Vec<usize> = columns[columns.len() - 1]
            .iter()
            .flat_map(|&i| children[i].iter().copied())
            .collect();
        if next.is_empty() {
            break;
        }
        columns.push(next);
    }

    let mut labels: Vec<Fitted> = vec![(Vec::new(), label_size); nodes.len()];
    let mut answers: Vec<Option<Fitted>> = vec![None; nodes.len()];
    // The left edge and width of the boxes of each column, and the width kept for its answers.
    let mut boxes: Vec<(f32, f32)> = Vec::new();
    let mut answer_w: Vec<f32> = Vec::new();
    let mut x = 0.0;
    for column in &columns {
        for &i in column {
            answers[i] = nodes[i].answer.as_deref().map(|answer| {
                font::fit_lines(
                    answer,
                    label_size,
                    min_size,
                    MAX_ANSWER_W,
                    ANSWER_LINES * line_h + 0.1,
                )
            });
        }
        let widest_answer = column
            .iter()
            .filter_map(|&i| answers[i].as_ref().map(text_w))
            .fold(0.0, f32::max);
        if !boxes.is_empty() {
            x += TRUNK + 2.0 * (LEAD + ANSWER_PAD) + widest_answer;
        }
        answer_w.push(widest_answer);
        let w = column
            .iter()
            .map(|&i| font::measure_text(&nodes[i].label, label_size) + 2.0 * PAD_X)
            .fold(MIN_BOX_W, f32::max)
            .min(MAX_BOX_W);
        for &i in column {
            labels[i] = font::fit_lines(
                &nodes[i].label,
                label_size,
                min_size,
                // A hair more than was measured, so a label the column was sized for is not wrapped.
                w - 2.0 * PAD_X + 0.1,
                MAX_LINES * line_h + 0.1,
            );
        }
        boxes.push((x, w));
        x += w;
    }
    let box_h: Vec<f32> = labels.iter().map(|l| text_h(l) + 2.0 * PAD_Y).collect();
    let row_h: Vec<f32> = (0..nodes.len())
        .map(|i| box_h[i].max(answers[i].as_ref().map_or(0.0, text_h)))
        .collect();
    let y = centres(&children, &row_h, root);

    let mut content = Bounds::empty();
    for (column, &(x, w)) in columns.iter().zip(&boxes) {
        for &i in column {
            content.add(x, y[i] - row_h[i] / 2.0, x + w, y[i] + row_h[i] / 2.0);
        }
    }
    let frame = Frame::around(content, diagram.title.as_deref(), theme);

    // ---- drawing ----
    let mut svg = SvgBuilder::new(frame.width, frame.height);
    if let Some(title) = &diagram.title {
        svg.title(frame.width / 2.0, Frame::TITLE_Y, title, theme);
    }
    let ink = theme.title_color.to_hex();
    let line = theme
        .line_on_surface(theme.title_color.interpolate(&theme.background, 0.45))
        .to_hex();
    for (depth, column) in columns.iter().enumerate() {
        let (bx, bw) = (boxes[depth].0 + frame.dx, boxes[depth].1);
        for &i in column {
            let cy = y[i] + frame.dy;

            if let Some((&first, &last)) = children[i].first().zip(children[i].last()) {
                let trunk = bx + bw + TRUNK;
                svg.line(bx + bw, cy, trunk, cy, &line, LINE_W);
                let (top, bottom) = (y[first] + frame.dy, y[last] + frame.dy);
                svg.line(trunk, top, trunk, bottom, &line, LINE_W);
            }
            if let Some(answer) = &answers[i] {
                // The branch is drawn up to the answer and on from it, never under it.
                let middle = bx - LEAD - ANSWER_PAD - answer_w[depth] / 2.0;
                let half = text_w(answer) / 2.0 + ANSWER_PAD;
                let trunk = bx - 2.0 * (LEAD + ANSWER_PAD) - answer_w[depth];
                svg.line(trunk, cy, middle - half, cy, &line, LINE_W);
                svg.line(middle + half, cy, bx, cy, &line, LINE_W);
                svg.text_lines(middle, cy, &answer.0, &ink, answer.1, None);
            }

            let conclusion = children[i].is_empty();
            let color = if conclusion {
                &theme.layers.apex
            } else {
                &theme.layers.base
            };
            let corner = if conclusion {
                // As round as a one-line box can be; a taller one keeps the same corners.
                ((line_h + 2.0 * PAD_Y) / 2.0) as u32
            } else {
                QUESTION_CORNER
            };
            svg.rect_rounded(
                bx,
                cy - box_h[i] / 2.0,
                bw,
                box_h[i],
                corner,
                &color.to_hex(),
                "none",
                0.0,
            );
            let (lines, size) = &labels[i];
            svg.text_lines(
                bx + bw / 2.0,
                cy,
                lines,
                &theme.text_on(color).to_hex(),
                *size,
                None,
            );
        }
    }
    svg.build(theme.backdrop_fill().as_deref())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_question_stands_in_the_middle_of_what_it_leads_to() {
        // 0 → (1 → (3, 4), 2)
        let children = vec![vec![1, 2], vec![3, 4], vec![], vec![], vec![]];
        let y = centres(&children, &[30.0; 5], 0);
        assert_eq!(y[1], (y[3] + y[4]) / 2.0);
        assert_eq!(y[0], (y[1] + y[2]) / 2.0);
        assert!(y[4] < y[2]);
    }

    #[test]
    fn a_question_taller_than_its_branches_keeps_clear_of_its_neighbours() {
        // 0 → (1, 2 → (4, 5), 3), and 2 is far taller than 4 and 5 together.
        let children = vec![vec![1, 2, 3], vec![], vec![4, 5], vec![], vec![], vec![]];
        let row_h = [30.0, 30.0, 200.0, 30.0, 30.0, 30.0];
        let y = centres(&children, &row_h, 0);
        assert!(y[2] - 100.0 >= y[1] + 15.0 + ROW_GAP - 0.01, "{y:?}");
        assert!(y[3] - 15.0 >= y[2] + 100.0 + ROW_GAP - 0.01, "{y:?}");
        assert_eq!(y[2], (y[4] + y[5]) / 2.0);
    }
}
