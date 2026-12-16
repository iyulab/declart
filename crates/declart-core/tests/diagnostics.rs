//! `render_diagnosed` reports what the engine changed to make labels fit.

use declart_core::render::DEFAULT_THEME;
use declart_core::{parse, render, render_diagnosed, DiagnosticCode};

fn state(first: &str) -> String {
    format!(
        "kind = \"state\"\n[[states]]\nid = \"s0\"\nlabel = \"{first}\"\n[[states]]\nid = \"s1\"\nlabel = \"B\"\n[[transitions]]\nfrom = \"s0\"\nto = \"s1\"\n"
    )
}

fn run(input: &str) -> (String, Vec<declart_core::Diagnostic>) {
    let diagram = parse(input).expect("valid declaration");
    render_diagnosed(&diagram, &DEFAULT_THEME, None).expect("renders")
}

/// Too long for even the largest state circle: wrapped, shrunk to the smallest size, and still cut.
const TOO_LONG: &str = "Awaiting approval from every regional compliance reviewer before release";

#[test]
fn a_label_cut_short_is_reported_with_the_label_as_declared() {
    let (svg, diagnostics) = run(&state(TOO_LONG));
    assert!(svg.contains('…'), "the picture shows the ellipsis");
    assert_eq!(diagnostics.len(), 1, "{diagnostics:?}");
    assert_eq!(diagnostics[0].code, DiagnosticCode::LabelTruncated);
    assert_eq!(diagnostics[0].code.as_str(), "label_truncated");
    assert_eq!(diagnostics[0].label, TOO_LONG);
    assert!(diagnostics[0].message.contains(TOO_LONG));
    assert!(!diagnostics[0].hint.is_empty());
}

#[test]
fn a_label_that_fits_is_not_reported() {
    // NEGATIVE: the same shape with a label that fits must stay silent.
    let (svg, diagnostics) = run(&state("느린시작"));
    assert!(!svg.contains('…'));
    assert!(diagnostics.is_empty(), "{diagnostics:?}");
}

#[test]
fn a_korean_label_with_a_space_grows_its_circle_instead_of_being_cut() {
    // 0.22.0 cut this label to "느린 시…"; the circle now grows to hold it.
    let (svg, diagnostics) = run(&state("느린 시작"));
    assert!(!svg.contains('…'));
    assert!(diagnostics.is_empty(), "{diagnostics:?}");
}

#[test]
fn the_picture_is_the_same_as_render_gives() {
    let input = state(TOO_LONG);
    let diagram = parse(&input).unwrap();
    let plain = render(&diagram, &DEFAULT_THEME).unwrap();
    let (svg, _) = render_diagnosed(&diagram, &DEFAULT_THEME, None).unwrap();
    assert_eq!(plain, svg);
}

#[test]
fn one_render_does_not_leak_into_the_next() {
    let (_, first) = run(&state(TOO_LONG));
    assert_eq!(first.len(), 1);
    let (_, second) = run(&state("느린시작"));
    assert!(second.is_empty(), "{second:?}");
}

#[test]
fn a_label_set_smaller_is_reported_as_shrunk_not_truncated() {
    // A flow step a little too wide for its box is shrunk, and nothing is missing from the picture.
    let mut input = String::from("kind = \"flow\"\n");
    for label in ["Plan", "Prepare the quarterly report", "Ship"] {
        input.push_str(&format!("[[items]]\nlabel = \"{label}\"\n"));
    }
    let (svg, diagnostics) = run(&input);
    for d in &diagnostics {
        assert_ne!(d.code, DiagnosticCode::LabelTruncated, "{d:?}");
    }
    assert!(!svg.contains('…'), "no text is dropped");
}

const LONG_TITLE: &str = "Awaiting approval from every regional compliance reviewer before release to all customers, and a second review by the board of every country the product is sold in before the date that was announced";

fn titled(title: &str, rest: &str) -> String {
    format!(
        "title = \"{title}\"
{rest}"
    )
}

#[test]
fn a_title_too_long_for_the_canvas_is_fitted_and_reported_in_every_kind() {
    let items = "[[items]]
label = \"A\"
[[items]]
label = \"B\"
";
    let nodes = "[[nodes]]
id = \"r\"
label = \"A\"
[[nodes]]
label = \"B\"
parent = \"r\"
";
    let quadrants: String = (0..4)
        .map(|i| {
            format!(
                "[[quadrants]]
label = \"q{i}\"
"
            )
        })
        .collect();
    let inputs = [
        format!(
            "kind = \"flow\"
view = \"process\"
{items}"
        ),
        format!(
            "kind = \"flow\"
view = \"cycle\"
{items}"
        ),
        format!(
            "kind = \"flow\"
view = \"funnel\"
{items}"
        ),
        "kind = \"flow\"
view = \"swimlane\"
[[items]]
label = \"A\"
actor = \"x\"
[[items]]
label = \"B\"
actor = \"y\"
"
        .to_string(),
        format!(
            "kind = \"tier\"
view = \"pyramid\"
{items}"
        ),
        format!(
            "kind = \"tier\"
view = \"concentric\"
{items}"
        ),
        format!(
            "kind = \"hierarchy\"
view = \"org_chart\"
{nodes}"
        ),
        format!(
            "kind = \"hierarchy\"
view = \"mind_map\"
{nodes}"
        ),
        format!(
            "kind = \"hierarchy\"
view = \"fishbone\"
effect = \"E\"
{nodes}[[nodes]]
label = \"C\"
"
        ),
        format!(
            "kind = \"matrix\"
x_axis = \"X\"
y_axis = \"Y\"
{quadrants}"
        ),
        "kind = \"hub_spoke\"
center = \"A\"
[[spokes]]
label = \"B\"
[[spokes]]
label = \"C\"
"
        .to_string(),
        "kind = \"venn\"
[[sets]]
label = \"A\"
[[sets]]
label = \"B\"
"
        .to_string(),
        "kind = \"timeline\"
[[events]]
date = \"2026-01\"
label = \"A\"
[[events]]
date = \"2026-02\"
label = \"B\"
"
        .to_string(),
        "kind = \"comparison\"
[[columns]]
label = \"c\"
[[rows]]
label = \"r\"
cells = [\"v\"]
"
        .to_string(),
        state("A"),
        "kind = \"system\"
[[nodes]]
id = \"a\"
label = \"A\"
[[nodes]]
id = \"b\"
label = \"B\"
[[links]]
from = \"a\"
to = \"b\"
"
        .to_string(),
    ];
    for input in &inputs {
        let (_, quiet) = run(&titled("Plan", input));
        assert!(
            quiet.is_empty(),
            "a short title is drawn as it is: {quiet:?}
{input}"
        );
        let (_, diagnostics) = run(&titled(LONG_TITLE, input));
        assert!(
            diagnostics.iter().any(|d| d.label == LONG_TITLE),
            "{input}
{diagnostics:?}"
        );
    }
}

#[test]
fn a_title_that_fits_on_two_lines_is_whole_and_not_reported() {
    let title = "Order intake, review and fulfilment across all sales regions";
    let (svg, diagnostics) = run(&titled(title, &state("A")));
    assert!(diagnostics.is_empty(), "{diagnostics:?}");
    let drawn = svg
        .split("</desc>")
        .nth(1)
        .expect("the picture follows the description");
    assert_eq!(drawn.matches("<tspan").count(), 2, "{drawn}");
}

#[test]
fn a_swimlane_actor_too_long_for_its_lane_is_reported() {
    let input = |actor: &str| {
        format!(
            "kind = \"flow\"
view = \"swimlane\"
[[items]]
label = \"A\"
actor = \"{actor}\"
[[items]]
label = \"B\"
actor = \"y\"
"
        )
    };
    let (_, wrapped) = run(&input("Regional compliance review office"));
    assert!(wrapped.is_empty(), "two lines hold it: {wrapped:?}");
    let (_, cut) = run(&input(LONG_TITLE));
    assert!(
        cut.iter()
            .any(|d| d.code == DiagnosticCode::LabelTruncated && d.label == LONG_TITLE),
        "{cut:?}"
    );
}

/// A label far longer than any box could hold: fitting it must cost time in proportion to the
/// box, not to the text. Before the cut moved into `font`, 15,000 characters took about five
/// seconds in a release build and the cost grew faster than the length.
fn very_long() -> String {
    "wide ".repeat(8_000)
}

#[test]
fn a_very_long_label_is_cut_at_a_bound_and_reported_in_every_kind_that_fits_labels() {
    let long = very_long();
    let inputs = [
        format!("kind = \"flow\"\n[[items]]\nlabel = \"{long}\"\n[[items]]\nlabel = \"B\"\n"),
        format!(
            "kind = \"hub_spoke\"\ncenter = \"{long}\"\n[[spokes]]\nlabel = \"A\"\n[[spokes]]\nlabel = \"B\"\n"
        ),
        format!(
            "kind = \"system\"\n[[nodes]]\nid = \"a\"\nlabel = \"{long}\"\n[[nodes]]\nid = \"b\"\nlabel = \"B\"\n[[links]]\nfrom = \"a\"\nto = \"b\"\n"
        ),
        state(&long),
    ];
    for input in &inputs {
        let started = std::time::Instant::now();
        let (svg, diagnostics) = run(input);
        assert!(
            started.elapsed() < std::time::Duration::from_secs(10),
            "fitting a very long label took {:?}",
            started.elapsed()
        );
        assert!(svg.contains('…'), "the picture shows the ellipsis");
        assert!(
            diagnostics
                .iter()
                .any(|d| d.code == DiagnosticCode::LabelTruncated && d.label == long),
            "{:?}",
            diagnostics.iter().map(|d| d.code).collect::<Vec<_>>()
        );
    }
}

/// The size of the `<text>` that shows exactly `label`, when one does.
fn drawn_size(svg: &str, label: &str) -> Option<f32> {
    let (before, _) = svg.split_once(&format!(">{label}</text>"))?;
    let tag = &before[before.rfind("<text")?..];
    let (_, rest) = tag.split_once("font-size=\"")?;
    rest.split_once('"')?.0.parse().ok()
}

#[test]
fn every_label_drawn_smaller_is_reported_in_every_kind() {
    let items = |head: &str, label: &str| {
        format!("{head}\n[[items]]\nlabel = \"{label}\"\n[[items]]\nlabel = \"B\"\n[[items]]\nlabel = \"C\"\n")
    };
    let nodes = |view: &str, label: &str| {
        format!("kind = \"hierarchy\"\nview = \"{view}\"\n[[nodes]]\nlabel = \"R\"\n[[nodes]]\nlabel = \"{label}\"\nparent = \"R\"\n[[nodes]]\nlabel = \"S\"\n{}", if view == "fishbone" { "" } else { "parent = \"R\"\n" })
    };
    let matrix = |x: &str, quadrant: &str, item: &str| {
        let rest = "[[quadrants]]\nlabel = \"q\"\n".repeat(3);
        let item = if item.is_empty() {
            String::new()
        } else {
            format!("[[items]]\nlabel = \"{item}\"\nquadrant = \"top-left\"\n")
        };
        format!("kind = \"matrix\"\nx_axis = \"{x}\"\ny_axis = \"Y\"\n[[quadrants]]\nlabel = \"{quadrant}\"\n{rest}{item}")
    };
    type Source<'a> = Box<dyn Fn(&str) -> String + 'a>;
    let sources: Vec<(&str, Source)> = vec![
        (
            "process",
            Box::new(|l| items("kind = \"flow\"\nview = \"process\"", l)),
        ),
        (
            "cycle",
            Box::new(|l| items("kind = \"flow\"\nview = \"cycle\"", l)),
        ),
        (
            "funnel",
            Box::new(|l| items("kind = \"flow\"\nview = \"funnel\"", l)),
        ),
        (
            "pyramid",
            Box::new(|l| items("kind = \"tier\"\nview = \"pyramid\"", l)),
        ),
        (
            "concentric",
            Box::new(|l| items("kind = \"tier\"\nview = \"concentric\"", l)),
        ),
        ("org_chart", Box::new(|l| nodes("org_chart", l))),
        ("mind_map", Box::new(|l| nodes("mind_map", l))),
        ("fishbone", Box::new(|l| nodes("fishbone", l))),
        ("matrix axis", Box::new(|l| matrix(l, "q0", ""))),
        ("matrix quadrant", Box::new(|l| matrix("X", l, ""))),
        ("matrix header", Box::new(|l| matrix("X", l, "a"))),
        ("matrix item", Box::new(|l| matrix("X", "q0", l))),
        (
            "timeline period",
            Box::new(|l| {
                format!("kind = \"timeline\"\n[[events]]\nlabel = \"{l}\"\nstart = \"2026-01\"\nend = \"2026-04\"\n[[events]]\nlabel = \"B\"\nstart = \"2026-05\"\nend = \"2026-12\"\n")
            }),
        ),
    ];
    let mut shrinks = std::collections::BTreeSet::new();
    for (name, source) in &sources {
        let (svg, quiet) = run(&source("Zz"));
        assert!(quiet.is_empty(), "{name}: {quiet:?}");
        let usual = drawn_size(&svg, "Zz").expect(name);
        for n in 3..90 {
            let label: String = "Abcdefghijklmnopqrstuvwxyz"
                .chars()
                .cycle()
                .take(n)
                .collect();
            let (svg, diagnostics) = run(&source(&label));
            let Some(size) = drawn_size(&svg, &label) else {
                continue;
            };
            let reported = diagnostics
                .iter()
                .any(|d| d.code == DiagnosticCode::LabelShrunk && d.label == label);
            // The other way round would fail on a shrink too small for the one decimal the SVG carries.
            assert!(
                reported || size >= usual,
                "{name}: {n} letters at {size}, usually {usual}, not reported"
            );
            if reported {
                shrinks.insert(*name);
            }
        }
    }
    // The check above says nothing about a kind whose label never shrank.
    for name in [
        "funnel",
        "pyramid",
        "concentric",
        "matrix axis",
        "matrix header",
        "matrix item",
        "timeline period",
    ] {
        assert!(
            shrinks.contains(name),
            "{name} was never set smaller: {shrinks:?}"
        );
    }
}
