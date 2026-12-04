/// Room kept between a title and each side of the canvas.
pub(crate) const TITLE_INSET: f32 = 12.0;
/// Most height a title takes — two lines at the default size, inside every kind's title band.
const TITLE_MAX_HEIGHT: f32 = 46.0;

pub struct SvgBuilder {
    width: f32,
    height: f32,
    elements: Vec<String>,
}

impl SvgBuilder {
    pub fn new(width: f32, height: f32) -> Self {
        Self {
            width,
            height,
            elements: Vec::new(),
        }
    }

    pub fn polygon(&mut self, points: &[(f32, f32)], fill: &str, stroke: &str) {
        self.polygon_stroked(points, fill, stroke, 0.0);
    }

    pub fn polygon_stroked(
        &mut self,
        points: &[(f32, f32)],
        fill: &str,
        stroke: &str,
        stroke_width: f32,
    ) {
        let pts: String = points
            .iter()
            .map(|(x, y)| format!("{:.1},{:.1}", x, y))
            .collect::<Vec<_>>()
            .join(" ");
        self.elements.push(format!(
            r#"<polygon points="{}" fill="{}" stroke="{}" stroke-width="{:.1}"/>"#,
            pts, fill, stroke, stroke_width
        ));
    }

    #[allow(clippy::too_many_arguments)]
    pub fn rect_rounded(
        &mut self,
        x: f32,
        y: f32,
        width: f32,
        height: f32,
        rx: u32,
        fill: &str,
        stroke: &str,
        stroke_width: f32,
    ) {
        self.elements.push(format!(
            r#"<rect x="{:.1}" y="{:.1}" width="{:.1}" height="{:.1}" rx="{}" fill="{}" stroke="{}" stroke-width="{:.1}"/>"#,
            x, y, width, height, rx, fill, stroke, stroke_width
        ));
    }

    pub fn circle(&mut self, cx: f32, cy: f32, r: f32, fill: &str, fill_opacity: f32) {
        self.elements.push(format!(
            r#"<circle cx="{:.1}" cy="{:.1}" r="{:.1}" fill="{}" fill-opacity="{:.2}"/>"#,
            cx, cy, r, fill, fill_opacity
        ));
    }

    pub fn line(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, stroke: &str, stroke_width: f32) {
        self.elements.push(format!(
            r#"<line x1="{:.1}" y1="{:.1}" x2="{:.1}" y2="{:.1}" stroke="{}" stroke-width="{:.1}"/>"#,
            x1, y1, x2, y2, stroke, stroke_width
        ));
    }

    /// A cubic Bézier curve from `p0` to `p1` with control points `c1` and `c2`, unfilled.
    pub fn path_cubic(
        &mut self,
        [p0, c1, c2, p1]: [(f32, f32); 4],
        stroke: &str,
        stroke_width: f32,
        dashed: bool,
    ) {
        let dash = if dashed {
            r#" stroke-dasharray="6,3""#
        } else {
            ""
        };
        self.elements.push(format!(
            r#"<path d="M{:.1},{:.1} C{:.1},{:.1} {:.1},{:.1} {:.1},{:.1}" fill="none" stroke="{}" stroke-width="{:.1}"{}/>"#,
            p0.0, p0.1, c1.0, c1.1, c2.0, c2.1, p1.0, p1.1, stroke, stroke_width, dash
        ));
    }

    /// A rounded rectangle, optionally dashed. `rx` is in pixels.
    #[allow(clippy::too_many_arguments)]
    pub fn rect_styled(
        &mut self,
        x: f32,
        y: f32,
        width: f32,
        height: f32,
        rx: u32,
        fill: &str,
        stroke: &str,
        stroke_width: f32,
        dashed: bool,
    ) {
        let dash = if dashed {
            r#" stroke-dasharray="6,3""#
        } else {
            ""
        };
        self.elements.push(format!(
            r#"<rect x="{:.1}" y="{:.1}" width="{:.1}" height="{:.1}" rx="{}" fill="{}" stroke="{}" stroke-width="{:.1}"{}/>"#,
            x, y, width, height, rx, fill, stroke, stroke_width, dash
        ));
    }

    /// A rounded rectangle tinted with `ink` at the given opacities, so it takes on whatever it
    /// sits on — a light page, a dark one or none at all.
    #[allow(clippy::too_many_arguments)]
    pub fn rect_tinted(
        &mut self,
        (x, y, width, height): (f32, f32, f32, f32),
        rx: u32,
        ink: &str,
        fill_opacity: f32,
        stroke_opacity: f32,
        stroke_width: f32,
    ) {
        self.elements.push(format!(
            r#"<rect x="{:.1}" y="{:.1}" width="{:.1}" height="{:.1}" rx="{}" fill="{}" fill-opacity="{:.2}" stroke="{}" stroke-opacity="{:.2}" stroke-width="{:.1}"/>"#,
            x, y, width, height, rx, ink, fill_opacity, ink, stroke_opacity, stroke_width
        ));
    }

    /// An SVG path from raw path data.
    pub fn path(&mut self, d: &str, fill: &str, stroke: &str, stroke_width: f32, dashed: bool) {
        let dash = if dashed {
            r#" stroke-dasharray="6,3""#
        } else {
            ""
        };
        self.elements.push(format!(
            r#"<path d="{}" fill="{}" stroke="{}" stroke-width="{:.1}"{}/>"#,
            d, fill, stroke, stroke_width, dash
        ));
    }

    /// An unfilled line through `points`, optionally dashed.
    pub fn polyline(
        &mut self,
        points: &[(f32, f32)],
        stroke: &str,
        stroke_width: f32,
        dashed: bool,
    ) {
        let pts: String = points
            .iter()
            .map(|(x, y)| format!("{:.1},{:.1}", x, y))
            .collect::<Vec<_>>()
            .join(" ");
        let dash = if dashed {
            r#" stroke-dasharray="6,3""#
        } else {
            ""
        };
        self.elements.push(format!(
            r#"<polyline points="{}" fill="none" stroke="{}" stroke-width="{:.1}" stroke-linejoin="round"{}/>"#,
            pts, stroke, stroke_width, dash
        ));
    }

    pub fn circle_stroked(
        &mut self,
        cx: f32,
        cy: f32,
        r: f32,
        fill: &str,
        stroke: &str,
        stroke_width: f32,
    ) {
        self.elements.push(format!(
            r#"<circle cx="{:.1}" cy="{:.1}" r="{:.1}" fill="{}" stroke="{}" stroke-width="{:.1}"/>"#,
            cx, cy, r, fill, stroke, stroke_width
        ));
    }

    pub fn line_dashed(
        &mut self,
        x1: f32,
        y1: f32,
        x2: f32,
        y2: f32,
        stroke: &str,
        stroke_width: f32,
    ) {
        self.elements.push(format!(
            r#"<line x1="{:.1}" y1="{:.1}" x2="{:.1}" y2="{:.1}" stroke="{}" stroke-width="{:.1}" stroke-dasharray="6,3"/>"#,
            x1, y1, x2, y2, stroke, stroke_width
        ));
    }

    pub fn text(&mut self, x: f32, y: f32, content: &str, fill: &str, font_size: f32) {
        self.elements.push(format!(
            r#"<text x="{:.1}" y="{:.1}" fill="{}" font-size="{:.1}" text-anchor="middle" dominant-baseline="middle">{}</text>"#,
            x, y, fill, font_size, escape_xml(content)
        ));
    }

    pub fn text_weighted(
        &mut self,
        x: f32,
        y: f32,
        content: &str,
        fill: &str,
        font_size: f32,
        bold: bool,
    ) {
        let weight = if bold { "bold" } else { "normal" };
        self.elements.push(format!(
            r#"<text x="{:.1}" y="{:.1}" fill="{}" font-size="{:.1}" font-weight="{}" text-anchor="middle" dominant-baseline="middle">{}</text>"#,
            x, y, fill, font_size, weight, escape_xml(content)
        ));
    }

    /// Sets `lines` centred on (`x`, `y`) — one `<text>` with a `<tspan>` per line, the block
    /// centred vertically. `weight` is `None` for text that carries no `font-weight`. A single
    /// line is written exactly as [`Self::text`] / [`Self::text_weighted`] write it.
    pub fn text_lines(
        &mut self,
        x: f32,
        y: f32,
        lines: &[String],
        fill: &str,
        font_size: f32,
        weight: Option<bool>,
    ) {
        if lines.len() <= 1 {
            let line = lines.first().map(String::as_str).unwrap_or("");
            match weight {
                Some(bold) => self.text_weighted(x, y, line, fill, font_size, bold),
                None => self.text(x, y, line, fill, font_size),
            }
            return;
        }
        let weight = match weight {
            Some(true) => r#" font-weight="bold""#,
            Some(false) => r#" font-weight="normal""#,
            None => "",
        };
        let line_height = font_size * crate::render::font::LINE_HEIGHT;
        let first_dy = -(lines.len() as f32 - 1.0) / 2.0 * line_height;
        let spans: String = lines
            .iter()
            .enumerate()
            .map(|(i, line)| {
                let dy = if i == 0 { first_dy } else { line_height };
                format!(
                    r#"<tspan x="{:.1}" dy="{:.1}">{}</tspan>"#,
                    x,
                    dy,
                    escape_xml(line)
                )
            })
            .collect();
        self.elements.push(format!(
            r#"<text x="{:.1}" y="{:.1}" fill="{}" font-size="{:.1}"{} text-anchor="middle" dominant-baseline="middle">{}</text>"#,
            x, y, fill, font_size, weight, spans
        ));
    }

    /// Sets a diagram's title centred on (`x`, `y`). A title wider than the canvas is set a little
    /// smaller, then on two lines, and is cut short with "…" only when that is still not enough.
    pub fn title(&mut self, x: f32, y: f32, title: &str, theme: &crate::render::theme::Theme) {
        let half = x.min(self.width - x) - TITLE_INSET;
        let size = theme.typography.title_size;
        // Never smaller than a label, so it still reads as the title.
        let min = theme.typography.label_size.min(size);
        let (lines, size) =
            crate::render::font::fit_lines(title, size, min, 2.0 * half, TITLE_MAX_HEIGHT);
        self.text_lines(x, y, &lines, &theme.title_color.to_hex(), size, None);
    }

    pub fn text_rotated(
        &mut self,
        x: f32,
        y: f32,
        content: &str,
        fill: &str,
        font_size: f32,
        degrees: f32,
    ) {
        self.elements.push(format!(
            r#"<text x="{:.1}" y="{:.1}" fill="{}" font-size="{:.1}" text-anchor="middle" dominant-baseline="middle" transform="rotate({:.1},{:.1},{:.1})">{}</text>"#,
            x, y, fill, font_size, degrees, x, y, escape_xml(content)
        ));
    }

    /// Closes the SVG. `background` is the backdrop fill painted under everything, or `None`
    /// for a transparent backdrop.
    pub fn build(self, background: Option<&str>) -> String {
        let elements = self.elements.join("\n  ");
        let backdrop = match background {
            Some(fill) => format!("<rect width=\"100%\" height=\"100%\" fill=\"{fill}\"/>\n  "),
            None => String::new(),
        };
        format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="{w:.0}" height="{h:.0}" viewBox="0 0 {w:.0} {h:.0}" font-family="{family}">
  {backdrop}{el}
</svg>"#,
            w = self.width,
            h = self.height,
            family = font_stack(&elements),
            backdrop = backdrop,
            el = elements,
        )
    }
}

/// The `font-family` of a picture whose text is `text`. Noto Sans, which the layout is measured
/// with, has no Hangul or kana, so a picture that uses them also names the fonts that do, on
/// Linux, macOS and Windows; without that the viewer picks any font that has the character.
///
/// Ideographs alone do not say which language they are in, and the same character is drawn
/// differently in each, so that choice stays with the viewer, which knows the page's language.
fn font_stack(text: &str) -> &'static str {
    let mut kana = false;
    for c in text.chars() {
        match c as u32 {
            0x1100..=0x11FF | 0x3131..=0x318E | 0xA960..=0xA97F | 0xAC00..=0xD7FF => {
                return "Noto Sans, Noto Sans KR, Noto Sans CJK KR, Apple SD Gothic Neo, Malgun Gothic, sans-serif";
            }
            0x3041..=0x309F | 0x30A1..=0x30FA | 0x30FC..=0x30FF | 0xFF66..=0xFF9D => kana = true,
            _ => {}
        }
    }
    if kana {
        "Noto Sans, Noto Sans JP, Noto Sans CJK JP, Hiragino Sans, Yu Gothic, Meiryo, sans-serif"
    } else {
        "Noto Sans, sans-serif"
    }
}

pub(crate) fn escape_xml(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn svg_document_has_xmlns() {
        let builder = SvgBuilder::new(100.0, 100.0);
        let svg = builder.build(Some("#ffffff"));
        assert!(svg.contains("xmlns=\"http://www.w3.org/2000/svg\""));
    }

    #[test]
    fn the_font_stack_names_a_font_for_the_script_in_the_picture() {
        let family = |label: &str| {
            let mut b = SvgBuilder::new(100.0, 100.0);
            b.text(10.0, 10.0, "API", "#000000", 14.0);
            b.text(10.0, 30.0, label, "#000000", 14.0);
            let svg = b.build(None);
            assert_eq!(svg.matches("font-family").count(), 1);
            let start = svg.find("font-family=\"").unwrap() + 13;
            svg[start..start + svg[start..].find('"').unwrap()].to_string()
        };
        assert_eq!(family("Plan · 100%"), "Noto Sans, sans-serif");
        assert_eq!(family("計画"), "Noto Sans, sans-serif");
        assert!(family("계획").contains("Malgun Gothic"));
        assert!(family("計画を立てる").contains("Hiragino Sans"));
        assert!(family("カナ 한글").contains("Malgun Gothic"));
    }

    #[test]
    fn polygon_appears_in_output() {
        let mut builder = SvgBuilder::new(200.0, 200.0);
        builder.polygon(
            &[(10.0, 10.0), (190.0, 10.0), (190.0, 100.0), (10.0, 100.0)],
            "#1a3a5c",
            "none",
        );
        let svg = builder.build(Some("#ffffff"));
        assert!(svg.contains("<polygon"));
        assert!(svg.contains("10.0,10.0"));
    }

    #[test]
    fn rect_rounded_produces_rect_element() {
        let mut builder = SvgBuilder::new(300.0, 200.0);
        builder.rect_rounded(10.0, 20.0, 100.0, 50.0, 8, "#336699", "none", 0.0);
        let svg = builder.build(Some("#ffffff"));
        assert!(svg.contains("<rect"), "should contain a <rect element");
        assert!(svg.contains("rx=\"8\""), "should have rx attribute");
        assert!(svg.contains("fill=\"#336699\""));
    }

    #[test]
    fn text_content_is_escaped() {
        let mut builder = SvgBuilder::new(200.0, 100.0);
        builder.text(100.0, 50.0, "A & B <C>", "#000000", 14.0);
        let svg = builder.build(Some("#ffffff"));
        assert!(svg.contains("&amp;"));
        assert!(svg.contains("&lt;"));
        assert!(svg.contains("&gt;"));
    }

    #[test]
    fn circle_stroked_has_stroke_attribute() {
        let mut b = SvgBuilder::new(200.0, 200.0);
        b.circle_stroked(100.0, 100.0, 30.0, "#ffffff", "#003087", 2.0);
        let svg = b.build(Some("#ffffff"));
        assert!(svg.contains("stroke=\"#003087\""));
        assert!(svg.contains("stroke-width=\"2.0\""));
    }

    #[test]
    fn line_dashed_contains_dasharray() {
        let mut b = SvgBuilder::new(200.0, 200.0);
        b.line_dashed(0.0, 0.0, 100.0, 100.0, "#000000", 1.5);
        let svg = b.build(Some("#ffffff"));
        assert!(svg.contains("stroke-dasharray"));
    }
}
