//! `venn` · `tradeoff`: three qualities at the corners of a triangle, what each two of them give on
//! the side between them. Nothing stands in the middle, because all three cannot be had together.

use crate::model::VennDiagram;
use crate::render::{
    font,
    frame::{Bounds, Frame},
    svg::SvgBuilder,
    theme::Theme,
};

const MIN_SIDE: f32 = 280.0;
const MIN_BOX_W: f32 = 96.0;
const MAX_BOX_W: f32 = 170.0;
const MAX_LABEL_W: f32 = 150.0;
const PAD_X: f32 = 12.0;
const PAD_Y: f32 = 10.0;
const MAX_LINES: f32 = 3.0;
/// Space between a side and its text, and between that text and the boxes at the corners.
const GAP: f32 = 10.0;
const CORNER: u32 = 6;
const LINE_W: f32 = 2.0;

pub fn render(diagram: &VennDiagram, theme: &Theme) -> String {
    let label_size = theme.typography.label_size;
    let max_h = MAX_LINES * label_size * font::LINE_HEIGHT + 0.1;
    let fit = |text: &str, width: f32| {
        let fitted = font::fit_lines(
            text,
            label_size,
            theme.typography.label_size_min,
            width,
            max_h,
        );
        let w = fitted
            .0
            .iter()
            .map(|l| font::measure_text(l, fitted.1))
            .fold(0.0, f32::max);
        let h = fitted.0.len().max(1) as f32 * fitted.1 * font::LINE_HEIGHT;
        (fitted, w, h)
    };

    // ---- layout ----
    let sets: Vec<_> = diagram
        .sets
        .iter()
        .map(|s| fit(&s.label, MAX_BOX_W - 2.0 * PAD_X))
        .collect();
    let size = |i: usize| {
        let (_, w, h) = &sets[i];
        ((w + 2.0 * PAD_X).max(MIN_BOX_W), h + 2.0 * PAD_Y)
    };
    // The text of the side that does not touch each corner.
    let sides: Vec<_> = (0..sets.len())
        .map(|corner| {
            diagram
                .intersections
                .iter()
                .find(|i| !i.sets.contains(&diagram.sets[corner].label))
                .map(|i| fit(&i.label, MAX_LABEL_W))
        })
        .collect();

    // The text under the bottom side stands between the two boxes at its ends.
    let under = sides[0].as_ref().map_or(0.0, |(_, w, _)| w + 2.0 * GAP);
    // It is centred on the side, so the wider box decides the room on both.
    let side = (size(1).0.max(size(2).0) + under).max(MIN_SIDE);
    let height = side * 3.0_f32.sqrt() / 2.0;
    let corners = [(0.0, 0.0), (side / 2.0, height), (-side / 2.0, height)];
    let mut content = Bounds::empty();
    for (i, &corner) in corners.iter().enumerate() {
        let (w, h) = size(i);
        content.add_centered(corner, w, h);
    }
    let at: Vec<Option<(f32, f32)>> = sides
        .iter()
        .enumerate()
        .map(|(corner, text)| {
            let (_, w, h) = text.as_ref()?;
            let middle = height / 2.0;
            // A slanted side comes closest to its text at the text's lower inner corner.
            let edge = (middle + h / 2.0) * (side / 2.0) / height + GAP + w / 2.0;
            let place = match corner {
                0 => (0.0, height + GAP + h / 2.0),
                1 => (-edge, middle),
                _ => (edge, middle),
            };
            content.add_centered(place, *w, *h);
            Some(place)
        })
        .collect();
    let frame = Frame::around(content, diagram.title.as_deref(), theme);
    let shift = |(x, y): (f32, f32)| (x + frame.dx, y + frame.dy);

    // ---- drawing ----
    let mut svg = SvgBuilder::new(frame.width, frame.height);
    if let Some(title) = &diagram.title {
        svg.title(frame.width / 2.0, Frame::TITLE_Y, title, theme);
    }
    let color = &theme.layers.apex;
    svg.polygon_stroked(
        &corners.map(shift),
        &color.interpolate(&theme.background, 0.9).to_hex(),
        &color.interpolate(&theme.background, 0.3).to_hex(),
        LINE_W,
    );
    for (text, place) in sides.iter().zip(&at) {
        if let (Some(((lines, size), _, _)), Some(place)) = (text, place) {
            let (x, y) = shift(*place);
            svg.text_lines(x, y, lines, &theme.title_color.to_hex(), *size, None);
        }
    }
    for (i, ((lines, font_size), _, _)) in sets.iter().enumerate() {
        let (x, y) = shift(corners[i]);
        let (w, h) = size(i);
        svg.rect_rounded(
            x - w / 2.0,
            y - h / 2.0,
            w,
            h,
            CORNER,
            &color.to_hex(),
            "none",
            0.0,
        );
        svg.text_lines(
            x,
            y,
            lines,
            &theme.text_on(color).to_hex(),
            *font_size,
            None,
        );
    }
    svg.build(theme.backdrop_fill().as_deref())
}
