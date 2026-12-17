use crate::model::{Emphasis, FieldsDiagram, FieldsPart};
use crate::render::{
    font,
    frame::{Bounds, Frame},
    svg::SvgBuilder,
    theme::Theme,
};

/// How wide a row is drawn: as wide as its labels need, between these two.
const MIN_ROW_W: f32 = 480.0;
const MAX_ROW_W: f32 = 960.0;
/// Widths of a field in a diagram of a single row, where a short one may be wider than its share.
const MIN_FIELD_W: f32 = 44.0;
const MAX_MIN_FIELD_W: f32 = 140.0;
/// The share of a single row that a field of open length takes.
const OPEN_SHARE: f32 = 0.2;
const CELL_GAP: f32 = 2.0;
const PAD_X: f32 = 5.0;
const PAD_Y: f32 = 8.0;
const MAX_LINES: f32 = 3.0;
const LENGTH_SIZE: f32 = 12.0;
/// How much wider than the measured regular weight a bold text is drawn, at most.
const BOLD: f32 = 1.1;

/// Where a field stands: left edge and width, first row and number of rows.
struct Cell {
    x: f32,
    w: f32,
    row: usize,
    rows: usize,
}

fn weight(f: &FieldsPart) -> f32 {
    match f.emphasis {
        Some(Emphasis::Primary) => BOLD,
        _ => 1.0,
    }
}

/// The width a field needs to show its label with no word split, on two lines or so.
fn needed(f: &FieldsPart, size: f32) -> f32 {
    let word = f
        .label
        .split_whitespace()
        .map(|w| font::measure_text(w, size))
        .fold(0.0, f32::max);
    let text = word.max(font::measure_text(&f.label, size) / 2.0) * weight(f);
    let length = f
        .length
        .map_or(0.0, |n| font::measure_text(&n.to_string(), LENGTH_SIZE));
    text.max(length) + 2.0 * PAD_X + CELL_GAP + 1.0
}

/// Rows of `word`, every width in exact proportion so that the rows line up.
fn in_rows(fields: &[FieldsPart], word: u64, size: f32) -> Vec<Cell> {
    let share = |n: u64| n.min(word) as f32 / word as f32;
    let row_w = fields
        .iter()
        .map(|f| needed(f, size) / f.length.map_or(1.0, share))
        .fold(MIN_ROW_W, f32::max)
        .min(MAX_ROW_W);
    let (mut row, mut used) = (0, 0);
    fields
        .iter()
        .map(|f| {
            let length = f.length.unwrap_or(word);
            let rows = (length / word).max(1) as usize;
            let cell = Cell {
                x: share(used) * row_w,
                w: share(length) * row_w,
                row,
                rows,
            };
            used += length.min(word);
            if used == word {
                used = 0;
                row += rows;
            }
            cell
        })
        .collect()
}

/// One row. Widths follow the lengths, but never below what the label needs.
fn in_one_row(fields: &[FieldsPart], size: f32) -> Vec<Cell> {
    let needs: Vec<f32> = fields
        .iter()
        .map(|f| needed(f, size).clamp(MIN_FIELD_W, MAX_MIN_FIELD_W))
        .collect();
    let total: f32 = fields
        .iter()
        .filter_map(|f| f.length)
        .map(|n| n as f32)
        .sum();
    let widest = needs.iter().copied().fold(0.0, f32::max);
    let mut x = 0.0;
    fields
        .iter()
        .zip(&needs)
        .map(|(f, need)| {
            let w = match f.length {
                Some(n) => need.max(n as f32 / total * MIN_ROW_W),
                None if total > 0.0 => need.max(OPEN_SHARE * MIN_ROW_W),
                None => widest,
            };
            x += w;
            Cell {
                x: x - w,
                w,
                row: 0,
                rows: 1,
            }
        })
        .collect()
}

pub fn render(diagram: &FieldsDiagram, theme: &Theme) -> String {
    let label_size = theme.typography.label_size;
    let line_h = label_size * font::LINE_HEIGHT;
    let length_h = LENGTH_SIZE * font::LINE_HEIGHT;

    // ---- layout ----
    let cells = match diagram.word {
        Some(word) => in_rows(&diagram.fields, word, label_size),
        None => in_one_row(&diagram.fields, label_size),
    };
    let labels: Vec<(Vec<String>, f32)> = diagram
        .fields
        .iter()
        .zip(&cells)
        .map(|(f, cell)| {
            font::fit_lines(
                &f.label,
                label_size,
                theme.typography.label_size_min,
                ((cell.w - CELL_GAP - 2.0 * PAD_X) / weight(f)).max(1.0),
                MAX_LINES * line_h + 0.1,
            )
        })
        .collect();
    let text_h = |i: usize| labels[i].0.len().max(1) as f32 * labels[i].1 * font::LINE_HEIGHT;
    let number_h = |f: &FieldsPart| if f.length.is_some() { length_h } else { 0.0 };
    // Every row has the same height, enough for each label in the rows its field takes.
    let row_h = diagram
        .fields
        .iter()
        .enumerate()
        .map(|(i, f)| (text_h(i) + number_h(f) + 2.0 * PAD_Y + CELL_GAP) / cells[i].rows as f32)
        .fold(line_h + 2.0 * PAD_Y + CELL_GAP, f32::max);

    let mut content = Bounds::empty();
    for cell in &cells {
        content.add(
            cell.x,
            cell.row as f32 * row_h,
            cell.x + cell.w - CELL_GAP,
            (cell.row + cell.rows) as f32 * row_h - CELL_GAP,
        );
    }
    let frame = Frame::around(content, diagram.title.as_deref(), theme);

    // ---- drawing ----
    let mut svg = SvgBuilder::new(frame.width, frame.height);
    if let Some(title) = &diagram.title {
        svg.title(frame.width / 2.0, Frame::TITLE_Y, title, theme);
    }
    let lengths = diagram.fields.iter().any(|f| f.length.is_some());
    for (i, (f, cell)) in diagram.fields.iter().zip(&cells).enumerate() {
        let (x, y) = (cell.x + frame.dx, cell.row as f32 * row_h + frame.dy);
        let (w, h) = (cell.w - CELL_GAP, cell.rows as f32 * row_h - CELL_GAP);
        let color = match f.emphasis {
            Some(Emphasis::Primary) => theme.layers.apex,
            Some(Emphasis::Secondary) => theme.layers.base.interpolate(&theme.background, 0.6),
            None => theme.layers.base,
        };
        let on = theme.text_on(&color).to_hex();
        // A dashed edge says that the length is open.
        let open = lengths && f.length.is_none();
        let (edge, edge_w) = if open {
            (theme.title_color.to_hex(), 1.5)
        } else {
            ("none".to_string(), 0.0)
        };
        svg.rect_styled(x, y, w, h, 0, &color.to_hex(), &edge, edge_w, open);

        let (lines, size) = &labels[i];
        let top = y + (h - text_h(i) - number_h(f)) / 2.0;
        let bold = matches!(f.emphasis, Some(Emphasis::Primary));
        let middle = x + w / 2.0;
        svg.text_lines(middle, top + text_h(i) / 2.0, lines, &on, *size, Some(bold));
        if let Some(length) = f.length {
            svg.text(
                middle,
                top + text_h(i) + length_h / 2.0,
                &length.to_string(),
                &on,
                LENGTH_SIZE,
            );
        }
    }
    svg.build(theme.backdrop_fill().as_deref())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parts(lengths: &[Option<u64>]) -> Vec<FieldsPart> {
        lengths
            .iter()
            .map(|&length| FieldsPart {
                label: "F".to_string(),
                length,
                emphasis: None,
            })
            .collect()
    }

    #[test]
    fn rows_line_up_and_a_long_field_takes_whole_rows() {
        let fields = parts(&[Some(8), Some(24), Some(16), Some(16), Some(64), None]);
        let cells = in_rows(&fields, 32, 14.0);
        assert_eq!(cells[0].w * 3.0, cells[1].w);
        assert_eq!(cells[2].w, cells[3].x);
        let at: Vec<(usize, usize)> = cells.iter().map(|c| (c.row, c.rows)).collect();
        assert_eq!(at, [(0, 1), (0, 1), (1, 1), (1, 1), (2, 2), (4, 1)]);
    }

    #[test]
    fn a_short_field_in_one_row_keeps_room_for_its_label() {
        let cells = in_one_row(&parts(&[Some(1), Some(11), Some(52)]), 14.0);
        assert_eq!(cells[0].w, MIN_FIELD_W);
        assert!(cells[1].w < cells[2].w);
    }

    #[test]
    fn fields_without_lengths_are_equally_wide() {
        let mut fields = parts(&[None; 3]);
        fields[1].label = "Longer".to_string();
        let cells = in_one_row(&fields, 14.0);
        assert!(cells.iter().all(|c| c.w == cells[0].w));
    }
}
