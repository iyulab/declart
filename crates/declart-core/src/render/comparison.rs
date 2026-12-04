use crate::model::{ComparisonDiagram, Emphasis};
use crate::render::{
    font,
    frame::{Bounds, Frame},
    svg::SvgBuilder,
    theme::Theme,
};

/// A column is as wide as its longest text on one line, between these two widths. A table with few
/// columns lets them be wider: they share [`SHARED_W`] before anything wraps.
const MIN_COL_W: f32 = 72.0;
const MAX_COL_W: f32 = 220.0;
const SHARED_W: f32 = 760.0;
const MAX_ROW_HEADER_W: f32 = 180.0;
const PAD_X: f32 = 10.0;
const PAD_Y: f32 = 10.0;
/// Most lines of text a cell holds before the text is set smaller, then cut.
const MAX_LINES: f32 = 3.0;
/// How much wider than the measured regular weight a bold text is drawn, at most.
const BOLD: f32 = 1.1;
const BORDER_W: f32 = 1.0;
const PRIMARY_W: f32 = 3.0;

type Fitted = (Vec<String>, f32);

pub fn render(diagram: &ComparisonDiagram, theme: &Theme) -> String {
    let label_size = theme.typography.label_size;

    let primary = |e: &Option<Emphasis>| matches!(e, Some(Emphasis::Primary));

    // ---- sizes, from the content ----
    let weight = |bold: bool| if bold { BOLD } else { 1.0 };
    let natural =
        |text: &str, bold: bool| font::measure_text(text, label_size) * weight(bold) + 2.0 * PAD_X;
    let row_header_w = diagram
        .rows
        .iter()
        .map(|r| natural(&r.label, primary(&r.emphasis)))
        .fold(MIN_COL_W, f32::max)
        .min(MAX_ROW_HEADER_W);
    let most = ((SHARED_W - row_header_w) / diagram.columns.len() as f32).max(MAX_COL_W);
    let col_w: Vec<f32> = diagram
        .columns
        .iter()
        .enumerate()
        .map(|(ci, column)| {
            diagram
                .rows
                .iter()
                .map(|r| {
                    natural(
                        &r.cells[ci],
                        primary(&r.emphasis) || primary(&column.emphasis),
                    )
                })
                .fold(natural(&column.label, true).max(MIN_COL_W), f32::max)
                .min(most)
        })
        .collect();

    let fit = |text: &str, width: f32, bold: bool| -> Fitted {
        font::fit_lines(
            text,
            label_size,
            theme.typography.label_size_min,
            // A hair more than was measured, so a text the column was sized for is not wrapped.
            (width - 2.0 * PAD_X) / weight(bold) + 0.1,
            MAX_LINES * label_size * font::LINE_HEIGHT + 0.1,
        )
    };
    let height = |texts: &[Fitted]| {
        texts
            .iter()
            .map(|(lines, size)| lines.len().max(1) as f32 * size * font::LINE_HEIGHT)
            .fold(label_size * font::LINE_HEIGHT, f32::max)
            + 2.0 * PAD_Y
    };
    let headers: Vec<Fitted> = diagram
        .columns
        .iter()
        .zip(&col_w)
        .map(|(c, w)| fit(&c.label, *w, true))
        .collect();
    let header_h = height(&headers);
    // The row's own label first, then its cells.
    let rows: Vec<Vec<Fitted>> = diagram
        .rows
        .iter()
        .map(|row| {
            let bold = primary(&row.emphasis);
            std::iter::once(fit(&row.label, row_header_w, bold))
                .chain(
                    (row.cells.iter().zip(&diagram.columns).zip(&col_w))
                        .map(|((cell, c), w)| fit(cell, *w, bold || primary(&c.emphasis))),
                )
                .collect()
        })
        .collect();
    let row_h: Vec<f32> = rows.iter().map(|r| height(r)).collect();

    let mut content = Bounds::empty();
    let table_w = row_header_w + col_w.iter().sum::<f32>();
    let table_h = header_h + row_h.iter().sum::<f32>();
    content.add(0.0, 0.0, table_w, table_h);
    let frame = Frame::around(content, diagram.title.as_deref(), theme);
    let (left, top) = (frame.dx, frame.dy);
    let (right, bottom) = (left + table_w, top + table_h);

    // The left edge of every column and the top edge of every row, with the far edge last.
    let edges = |start: f32, sizes: &[f32]| -> Vec<f32> {
        let mut at = start;
        std::iter::once(start)
            .chain(sizes.iter().map(|s| {
                at += s;
                at
            }))
            .collect()
    };
    let xs = edges(left + row_header_w, &col_w);
    let ys = edges(top + header_h, &row_h);

    // ---- drawing ----
    let mut svg = SvgBuilder::new(frame.width, frame.height);
    if let Some(title) = &diagram.title {
        svg.title(frame.width / 2.0, Frame::TITLE_Y, title, theme);
    }

    let col_header = theme.layers.apex;
    let row_header = theme.layers.apex.interpolate(&theme.layers.base, 0.3);
    let secondary = |color: &crate::render::theme::Color, e: &Option<Emphasis>| match e {
        Some(Emphasis::Secondary) => color.interpolate(&theme.layers.base, 0.7),
        _ => *color,
    };

    svg.polygon(
        &rect(left, top, row_header_w, header_h),
        &col_header.to_hex(),
        "none",
    );
    for (ci, column) in diagram.columns.iter().enumerate() {
        let fill = secondary(&col_header, &column.emphasis);
        svg.polygon(
            &rect(xs[ci], top, col_w[ci], header_h),
            &fill.to_hex(),
            "none",
        );
        let (lines, size) = &headers[ci];
        svg.text_lines(
            xs[ci] + col_w[ci] / 2.0,
            top + header_h / 2.0,
            lines,
            &theme.text_on(&fill).to_hex(),
            *size,
            Some(true),
        );
    }

    let even = theme.layers.base.interpolate(&theme.background, 0.5);
    let odd = theme.background;
    for (ri, row) in diagram.rows.iter().enumerate() {
        let fill = secondary(&row_header, &row.emphasis);
        let mid = ys[ri] + row_h[ri] / 2.0;
        svg.polygon(
            &rect(left, ys[ri], row_header_w, row_h[ri]),
            &fill.to_hex(),
            "none",
        );
        let (lines, size) = &rows[ri][0];
        svg.text_lines(
            left + row_header_w / 2.0,
            mid,
            lines,
            &theme.text_on(&fill).to_hex(),
            *size,
            Some(primary(&row.emphasis)),
        );

        let fill = if ri % 2 == 0 { even } else { odd };
        svg.polygon(
            &rect(xs[0], ys[ri], right - xs[0], row_h[ri]),
            &fill.to_hex(),
            "none",
        );
        for (ci, column) in diagram.columns.iter().enumerate() {
            let (lines, size) = &rows[ri][ci + 1];
            if row.cells[ci].is_empty() {
                continue;
            }
            svg.text_lines(
                xs[ci] + col_w[ci] / 2.0,
                mid,
                lines,
                &theme.text_on(&fill).to_hex(),
                *size,
                (primary(&row.emphasis) || primary(&column.emphasis)).then_some(true),
            );
        }
    }

    let border = theme
        .layers
        .apex
        .interpolate(&theme.background, 0.5)
        .to_hex();
    for y in std::iter::once(&top).chain(&ys) {
        svg.line(left, *y, right, *y, &border, BORDER_W);
    }
    for x in std::iter::once(&left).chain(&xs) {
        svg.line(*x, top, *x, bottom, &border, BORDER_W);
    }

    // The primary column and row are ringed over the grid.
    let ring = theme.layers.apex.to_hex();
    for (ci, _) in diagram
        .columns
        .iter()
        .enumerate()
        .filter(|(_, c)| primary(&c.emphasis))
    {
        svg.polygon_stroked(
            &rect(xs[ci], top, col_w[ci], table_h),
            "none",
            &ring,
            PRIMARY_W,
        );
    }
    for (ri, _) in diagram
        .rows
        .iter()
        .enumerate()
        .filter(|(_, r)| primary(&r.emphasis))
    {
        svg.polygon_stroked(
            &rect(left, ys[ri], table_w, row_h[ri]),
            "none",
            &ring,
            PRIMARY_W,
        );
    }

    svg.build(theme.backdrop_fill().as_deref())
}

fn rect(x: f32, y: f32, w: f32, h: f32) -> [(f32, f32); 4] {
    [(x, y), (x + w, y), (x + w, y + h), (x, y + h)]
}

#[cfg(test)]
mod tests {
    use crate::render::{render_diagnosed, DEFAULT_THEME};

    fn table(columns: &[&str], rows: &[(&str, &[&str])], extra: &str) -> String {
        let mut s = String::from("kind = \"comparison\"\n");
        for c in columns {
            s += &format!("[[columns]]\nlabel = \"{c}\"\n");
        }
        for (label, cells) in rows {
            s += &format!("[[rows]]\nlabel = \"{label}\"\ncells = {cells:?}\n");
        }
        s + extra
    }

    fn draw(input: &str) -> (String, usize, f32) {
        let (svg, notes) =
            render_diagnosed(&crate::parse(input).unwrap(), &DEFAULT_THEME, None).unwrap();
        let w = svg
            .split("width=\"")
            .nth(1)
            .unwrap()
            .split('"')
            .next()
            .unwrap();
        (svg.clone(), notes.len(), w.parse().unwrap())
    }

    #[test]
    fn the_table_grows_with_its_columns_and_keeps_every_cell_whole() {
        let columns: Vec<String> = (1..=16).map(|i| format!("Quarter {i}")).collect();
        let columns: Vec<&str> = columns.iter().map(String::as_str).collect();
        let cells = vec!["1,250,000"; 16];
        let rows: Vec<(&str, &[&str])> = vec![("Revenue", &cells); 20];
        let (_, notes, wide) = draw(&table(&columns, &rows, ""));
        assert_eq!(notes, 0);
        let (_, _, narrow) = draw(&table(&columns[..2], &[("Revenue", &cells[..2])], ""));
        assert!(narrow < 400.0 && wide > 1200.0, "{narrow} {wide}");
    }

    #[test]
    fn a_column_is_as_wide_as_its_own_text() {
        let long = "Delivered in the second half";
        let (_, notes, both) = draw(&table(&["A", "B"], &[("r", &[long, long])], ""));
        let (_, _, one) = draw(&table(&["A", "B"], &[("r", &[long, "x"])], ""));
        assert_eq!(notes, 0);
        assert!(one < both - 50.0, "{one} {both}");
    }

    #[test]
    fn a_primary_column_is_bold_and_ringed_and_a_secondary_one_is_paler() {
        let base = table(&["A"], &[("r", &["v"])], "");
        let with = |e: &str| {
            draw(
                &table(
                    &["A"],
                    &[("r", &["v"])],
                    &format!("[[columns]]\nlabel = \"B\"\nemphasis = \"{e}\"\n"),
                )
                .replace("[\"v\"]", "[\"v\", \"w\"]"),
            )
            .0
        };
        let count = |svg: &str, what: &str| svg.matches(what).count();
        assert_eq!(count(&draw(&base).0, "stroke-width=\"3.0\""), 0);
        let (p, s) = (with("primary"), with("secondary"));
        assert_eq!(
            count(&p, "font-weight=\"bold\""),
            count(&s, "font-weight=\"bold\"") + 1
        );
        assert!(p.contains("stroke-width=\"3") && !s.contains("stroke-width=\"3"));
        assert_ne!(p, s);
    }
}
