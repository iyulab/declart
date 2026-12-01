pub(crate) mod comparison;
pub(crate) mod concentric;
pub(crate) mod cycle;
pub(crate) mod decision;
pub(crate) mod fields;
pub(crate) mod fishbone;
pub(crate) mod flow;
pub(crate) mod font;
pub(crate) mod frame;
pub(crate) mod funnel;
pub(crate) mod hub_spoke;
pub(crate) mod matrix;
pub(crate) mod mind_map;
pub(crate) mod org_chart;
pub(crate) mod process;
pub(crate) mod pyramid;
pub(crate) mod stack;
pub(crate) mod state;
pub(crate) mod status;
mod svg;
pub(crate) mod swimlane;
pub(crate) mod system;
pub mod theme;
pub(crate) mod timeline;
pub(crate) mod tradeoff;
pub(crate) mod venn;

pub use theme::{Theme, ACCESSIBLE_THEME, DARK_THEME, DEFAULT_THEME, MONOCHROME_THEME, WARM_THEME};

use crate::{model::VennView, DeclartError, Diagram};

/// Renders `diagram` to an SVG string using the given `theme`.
pub fn render(diagram: &Diagram, theme: &Theme) -> Result<String, DeclartError> {
    render_opts(diagram, theme, None)
}

/// Renders `diagram` to an SVG string. When `width` is `Some(px)`, the outer SVG viewport is
/// scaled to that pixel width while the internal viewBox is preserved.
pub fn render_opts(
    diagram: &Diagram,
    theme: &Theme,
    width: Option<u32>,
) -> Result<String, DeclartError> {
    let svg = match diagram {
        Diagram::Flow(d) => flow::render_flow(d, theme),
        Diagram::Tier(d) => flow::render_tier(d, theme),
        Diagram::Hierarchy(d) => flow::render_hierarchy(d, theme),
        Diagram::Matrix(d) => matrix::render(d, theme),
        Diagram::HubSpoke(d) => hub_spoke::render(d, theme),
        Diagram::Venn(d) => match d.view {
            VennView::Overlap => venn::render(d, theme),
            VennView::Tradeoff => tradeoff::render(d, theme),
        },
        Diagram::Timeline(d) => timeline::render(d, theme),
        Diagram::Comparison(d) => comparison::render(d, theme),
        Diagram::State(d) => state::render(d, theme),
        Diagram::System(d) => system::render(d, theme),
        Diagram::Stack(d) => stack::render(d, theme),
        Diagram::Fields(d) => fields::render(d, theme),
    };
    let svg = with_text_equivalent(svg, diagram);
    if let Some(w) = width {
        Ok(apply_width(svg, w))
    } else {
        Ok(svg)
    }
}

/// Renders `diagram` like [`render_opts`] and also returns what the engine changed to make the labels
/// fit — labels cut short with "…" and labels set smaller. An empty list means the picture carries
/// every label as declared.
pub fn render_diagnosed(
    diagram: &Diagram,
    theme: &Theme,
    width: Option<u32>,
) -> Result<(String, Vec<crate::Diagnostic>), DeclartError> {
    let (svg, diagnostics) = crate::diagnostic::collect(|| render_opts(diagram, theme, width));
    svg.map(|svg| (svg, diagnostics))
}

/// Marks the SVG as one image and gives it its accessible name and description — `role="img"`
/// on the root, then `<title>` and `<desc>` as its first children, which SVG-AAM maps to the
/// name and description without `id` references (several diagrams inlined in one page cannot
/// collide).
fn with_text_equivalent(svg: String, diagram: &Diagram) -> String {
    let Some(open_end) = svg.find('>') else {
        return svg;
    };
    let title = svg::escape_xml(&crate::describe::accessible_name(diagram));
    let desc = svg::escape_xml(&crate::describe::describe(diagram));
    // A declared `lang` is on the root so a reader of the page switches voice and hyphenation
    // for the diagram; a declaration without one adds nothing.
    let lang = crate::describe::declared_lang(diagram)
        .map(|tag| format!(" lang=\"{}\"", svg::escape_xml(tag)))
        .unwrap_or_default();
    format!(
        "{}{} role=\"img\">
  <title>{}</title>
  <desc>{}</desc>{}",
        &svg[..open_end],
        lang,
        title,
        desc,
        &svg[open_end + 1..]
    )
}

/// Rescales the outer SVG viewport to `target_w` pixels wide, preserving aspect ratio.
/// The internal viewBox is kept unchanged so all coordinates remain valid.
fn apply_width(svg: String, target_w: u32) -> String {
    // SVG header format: <svg xmlns="..." width="{w}" height="{h}" viewBox="0 0 {w} {h}">
    let nat_w = extract_attr(&svg, "width=\"").unwrap_or(600.0);
    let nat_h = extract_attr(&svg, "height=\"").unwrap_or(400.0);
    let scale = target_w as f32 / nat_w;
    let new_h = (nat_h * scale).round() as u32;

    // Replace the first occurrence of width="..." and height="..." in the svg element
    let svg = replace_first_attr(svg, "width=\"", nat_w, target_w as f32);
    replace_first_attr(svg, "height=\"", nat_h, new_h as f32)
}

fn extract_attr(svg: &str, prefix: &str) -> Option<f32> {
    // prefix includes the opening quote, e.g. `width="`; value ends at the next `"`
    let start = svg.find(prefix)? + prefix.len();
    let end = svg[start..].find('"')? + start;
    svg[start..end].parse().ok()
}

fn replace_first_attr(svg: String, prefix: &str, _old_val: f32, new_val: f32) -> String {
    if let Some(start) = svg.find(prefix) {
        let after_prefix = start + prefix.len();
        if let Some(end_offset) = svg[after_prefix..].find('"') {
            let end = after_prefix + end_offset;
            let new_val_str = format!("{}", new_val as u32);
            return format!("{}{}{}", &svg[..after_prefix], new_val_str, &svg[end..]);
        }
    }
    svg
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The box each upright line of text takes, read back from the SVG: (text, x0, y0, x1, y1).
    fn text_boxes(svg: &str) -> Vec<(String, f32, f32, f32, f32)> {
        let attr = |tag: &str, name: &str| -> f32 {
            let start = tag.find(&format!(" {name}=\"")).unwrap() + name.len() + 3;
            let end = start + tag[start..].find('"').unwrap();
            tag[start..end].parse().unwrap()
        };
        let mut boxes = Vec::new();
        for text in svg.split("<text ").skip(1) {
            let text = &text[..text.find("</text>").unwrap()];
            let (tag, body) = text.split_once('>').unwrap();
            if tag.contains("rotate(") {
                continue;
            }
            let tag = format!(" {tag}");
            let (x, mut y, size) = (attr(&tag, "x"), attr(&tag, "y"), attr(&tag, "font-size"));
            let mut add = |line: &str, y: f32| {
                let half = font::measure_text(line, size) / 2.0;
                // The letters themselves, without the line spacing.
                let up = size * 0.5;
                boxes.push((line.to_string(), x - half, y - up, x + half, y + up));
            };
            if body.starts_with("<tspan") {
                for span in body.split("<tspan").skip(1) {
                    let (span_tag, line) = span.split_once('>').unwrap();
                    y += attr(span_tag, "dy");
                    add(line.trim_end_matches("</tspan>"), y);
                }
            } else {
                add(body, y);
            }
        }
        boxes
    }

    fn assert_text_is_clear(name: &str, input: &str) {
        let diagram = crate::parse_auto(input).unwrap_or_else(|e| panic!("{name}: {e}"));
        let svg = render(&diagram, &DEFAULT_THEME).unwrap();
        let (w, h) = (
            extract_attr(&svg, "width=\"").unwrap(),
            extract_attr(&svg, "height=\"").unwrap(),
        );
        let boxes = text_boxes(&svg);
        assert!(!boxes.is_empty(), "{name}: no text found");
        for (i, a) in boxes.iter().enumerate() {
            assert!(
                a.1 >= 0.0 && a.2 >= 0.0 && a.3 <= w && a.4 <= h,
                "{name}: {a:?} is outside {w} x {h}"
            );
            for b in &boxes[i + 1..] {
                let apart = a.3 <= b.1 || b.3 <= a.1 || a.4 <= b.2 || b.4 <= a.2;
                assert!(apart, "{name}: {a:?} and {b:?} overlap");
            }
        }
    }

    /// `input` with `words` added to every label and to every reference to one.
    fn with_longer_labels(input: &str, words: &str) -> String {
        const NAMES: &[&str] = &[
            "label", "title", "parent", "actor", "from", "to", "trigger", "center", "effect",
            "x_axis", "y_axis", "x_low", "x_high", "y_low", "y_high", "initial", "final", "group",
            "stack",
        ];
        input
            .lines()
            .map(|line| match line.split_once('=') {
                Some((key, value))
                    if NAMES.contains(&key.trim()) && value.trim().ends_with('"') =>
                {
                    format!("{key}={}{words}\"", value.trim_end().trim_end_matches('"'))
                }
                _ => line.to_string(),
            })
            .collect::<Vec<_>>()
            .join(
                "
",
            )
    }

    /// Every declaration in `spec/kinds`, as written and with each label made a few words longer.
    #[test]
    fn text_does_not_overlap_or_leave_the_canvas_in_any_spec_example() {
        let kinds = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../spec/kinds");
        let (mut seen, mut stretched) = (0, 0);
        for kind in std::fs::read_dir(kinds).unwrap().flatten() {
            let Ok(files) = std::fs::read_dir(kind.path().join("valid")) else {
                continue;
            };
            for file in files.flatten() {
                let path = file.path();
                if path.extension().is_none_or(|e| e != "toml") {
                    continue;
                }
                let input = std::fs::read_to_string(&path).unwrap();
                let name = path.display().to_string();
                assert_text_is_clear(&name, &input);
                for words in [
                    " of the plan",
                    " 검토 결과 반영",
                    " that everyone agreed on last year",
                ] {
                    let longer = with_longer_labels(&input, words);
                    // An edit that breaks a reference is skipped.
                    if crate::parse(&longer).is_ok() {
                        assert_text_is_clear(&format!("{name} +{words}"), &longer);
                        stretched += 1;
                    }
                }
                seen += 1;
            }
        }
        assert!(
            seen > 30 && stretched > 60,
            "only {seen} examples, {stretched} longer"
        );
    }

    #[test]
    fn text_does_not_overlap_where_boxes_or_links_crowd() {
        for (name, input) in [
            (
                "a link routed above the groups",
                include_str!("testdata/system_link_above_groups.json"),
            ),
            (
                "a mind map with many branches",
                include_str!("testdata/mind_map_crowded.json"),
            ),
        ] {
            assert_text_is_clear(name, input);
        }
    }

    #[test]
    fn fishbone_text_does_not_overlap_or_leave_the_canvas() {
        for (groups, items) in [(2, 1), (3, 4), (4, 3), (9, 6), (20, 2)] {
            let mut input = String::from(
                "kind = \"hierarchy\"\nview = \"fishbone\"\neffect = \"Late delivery\"\n",
            );
            for g in 0..groups {
                input += &format!("[[nodes]]\nlabel = \"Cause group {g}\"\n");
                for i in 0..items {
                    input += &format!(
                        "[[nodes]]\nlabel = \"Contributing factor {g}.{i} 작업 표준 미준수\"\nparent = \"Cause group {g}\"\n"
                    );
                }
            }
            assert_text_is_clear(&format!("{groups} groups of {items}"), &input);
        }
    }

    #[test]
    fn timeline_text_does_not_overlap_or_leave_the_canvas() {
        // Milestones in clusters, whose labels are far wider than the distance between them.
        for gap_days in [1, 5, 12, 40] {
            let mut input = String::from("kind = \"timeline\"\ntitle = \"Plan\"\n");
            for i in 0..12 {
                let day = i * gap_days;
                let (year, month, day) = (2024 + day / 336, day % 336 / 28 + 1, day % 28 + 1);
                input += &format!(
                    "[[events]]\ndate = \"{year}-{month:02}-{day:02}\"\nlabel = \"Milestone {i} approved by the board\"\nstatus = \"warning\"\n"
                );
            }
            input +=
                "[[events]]\ndate = \"2027-06-01\"\nlabel = \"The last milestone of them all\"\n";
            input += "[[events]]\nstart = \"2027-05-28\"\nend = \"2027-05-30\"\nlabel = \"Final acceptance audit\"\n";
            assert_text_is_clear(&format!("{gap_days} days apart"), &input);
        }
    }

    #[test]
    fn fields_text_does_not_overlap_or_leave_the_canvas() {
        for name in ["F", "Urgent pointer", "흐름 레이블", "Identification"] {
            for (word, lengths) in [
                ("", vec![1, 11, 52]),
                ("", vec![1; 24]),
                ("word = 32", [vec![1; 8], vec![8, 16, 128]].concat()),
                ("word = 64", [vec![1; 4], vec![60, 4, 60]].concat()),
            ] {
                let mut input = format!("kind = \"fields\"\ntitle = \"T\"\n{word}\n");
                for (i, n) in lengths.iter().enumerate() {
                    input += &format!("[[fields]]\nlabel = \"{name} {i}\"\nlength = {n}\n");
                }
                assert_text_is_clear(&format!("{name} {word} {lengths:?}"), &input);
            }
        }
    }

    #[test]
    fn tradeoff_text_does_not_overlap_or_leave_the_canvas() {
        let long = "what both of them give when the third is given up for good";
        for sets in [
            ["A", "B", "C"],
            [
                "Consistency of every read",
                "가용성을 끝까지 지킨다",
                "Partition tolerance",
            ],
        ] {
            for label in ["x", "함께 고른 둘의 이름", long] {
                for pairs in [vec![], vec![(1, 2)], vec![(0, 1), (0, 2), (1, 2)]] {
                    let mut input =
                        String::from("kind = \"venn\"\nview = \"tradeoff\"\ntitle = \"T\"\n");
                    for set in sets {
                        input += &format!("[[sets]]\nlabel = \"{set}\"\n");
                    }
                    for (a, b) in &pairs {
                        input += &format!("[[intersections]]\nsets = [\"{}\", \"{}\"]\nlabel = \"{label} {a}{b}\"\n", sets[*a], sets[*b]);
                    }
                    assert_text_is_clear(&format!("{sets:?} {label} {pairs:?}"), &input);
                }
            }
        }
    }

    #[test]
    fn radial_pictures_are_drawn_close_around_their_content() {
        for input in [
            "kind = \"hub_spoke\"\ncenter = \"Hub\"\nspokes = [{label=\"A\"},{label=\"B\"},{label=\"C\"}]",
            "kind = \"flow\"\nview = \"cycle\"\nitems = [{label=\"A\"},{label=\"B\"},{label=\"C\"}]",
            "kind = \"hierarchy\"\nview = \"mind_map\"\nnodes = [{label=\"R\"},{label=\"A\",parent=\"R\"},{label=\"B\",parent=\"R\"},{label=\"C\",parent=\"B\"}]",
        ] {
            let svg = render(&crate::parse(input).unwrap(), &DEFAULT_THEME).unwrap();
            let h = extract_attr(&svg, "height=\"").unwrap();
            let boxes = text_boxes(&svg);
            let top = boxes.iter().map(|b| b.2).fold(f32::INFINITY, f32::min);
            let bottom = boxes.iter().map(|b| b.4).fold(0.0, f32::max);
            assert!(top < 60.0 && h - bottom < 60.0, "{input}: {top} … {bottom} of {h}");
        }
    }

    #[test]
    fn apply_width_scales_height_proportionally() {
        let svg = r#"<svg xmlns="http://www.w3.org/2000/svg" width="600" height="400" viewBox="0 0 600 400"></svg>"#.to_string();
        let result = apply_width(svg, 300);
        assert!(result.contains("width=\"300\""), "width should be 300");
        assert!(
            result.contains("height=\"200\""),
            "height should scale to 200"
        );
        assert!(
            result.contains("viewBox=\"0 0 600 400\""),
            "viewBox should be unchanged"
        );
    }

    #[test]
    fn apply_width_same_size_is_identity() {
        let svg = r#"<svg xmlns="http://www.w3.org/2000/svg" width="600" height="380" viewBox="0 0 600 380"></svg>"#.to_string();
        let result = apply_width(svg.clone(), 600);
        assert!(result.contains("width=\"600\""));
        assert!(result.contains("height=\"380\""));
    }
}
