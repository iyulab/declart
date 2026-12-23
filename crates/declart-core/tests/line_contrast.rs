//! A line that says something — what a transition leads to, which node hangs from which, which date a label belongs
//! to — reaches 3:1 against the surface it is drawn on (WCAG 2.2 SC 1.4.11), in every built-in theme.

use declart_core::parse;
use declart_core::render::{render, Theme};
use std::path::{Path, PathBuf};

/// Lines the picture reads without: a table's grid and a matrix's axes (drawn between filled cells), the borders
/// between swimlanes (every lane is named, every step stands in its own).
const NOT_NEEDED_TO_READ: &[&str] = &["comparison", "matrix", "view_swimlane"];

fn examples() -> Vec<PathBuf> {
    let kinds = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../spec/kinds");
    let mut files = Vec::new();
    for kind in std::fs::read_dir(kinds).unwrap().flatten() {
        let valid = kind.path().join("valid");
        if valid.is_dir() {
            files.extend(
                std::fs::read_dir(valid)
                    .unwrap()
                    .flatten()
                    .map(|f| f.path())
                    .filter(|f| f.extension().is_some_and(|e| e == "toml")),
            );
        }
    }
    files.sort();
    files
}

fn luminance(hex: &str) -> f32 {
    let channel = |i: usize| {
        let v = f32::from(u8::from_str_radix(&hex[i..i + 2], 16).unwrap()) / 255.0;
        if v <= 0.039_28 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * channel(1) + 0.7152 * channel(3) + 0.0722 * channel(5)
}

fn contrast(a: &str, b: &str) -> f32 {
    let (a, b) = (luminance(a), luminance(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

fn attribute<'a>(tag: &'a str, name: &str) -> Option<&'a str> {
    let rest = &tag[tag.find(&format!(" {name}=\""))? + name.len() + 3..];
    Some(&rest[..rest.find('"')?])
}

/// The colour of every line and open path in the picture, and of the backdrop behind them.
fn strokes(svg: &str) -> (String, Vec<String>) {
    let tags: Vec<&str> = svg.split('<').skip(1).collect();
    let backdrop = tags
        .iter()
        .find(|t| t.starts_with("rect "))
        .and_then(|t| attribute(t, "fill"))
        .expect("the backdrop is the first rectangle");
    let lines = tags
        .iter()
        .filter(|t| {
            t.starts_with("line ")
                || (t.starts_with("path ") && attribute(t, "fill") == Some("none"))
        })
        .filter_map(|t| attribute(t, "stroke"))
        .map(str::to_owned)
        .collect();
    (backdrop.to_owned(), lines)
}

#[test]
fn lines_that_carry_meaning_are_seen_in_every_theme() {
    let mut measured = 0;
    let mut faint = Vec::new();
    for file in examples() {
        let name = file.to_string_lossy().replace('\\', "/");
        if NOT_NEEDED_TO_READ.iter().any(|skip| name.contains(skip)) {
            continue;
        }
        let diagram = parse(&std::fs::read_to_string(&file).unwrap()).unwrap();
        for theme in Theme::names() {
            let (backdrop, lines) = strokes(&render(&diagram, Theme::by_name(theme)).unwrap());
            for line in lines {
                measured += 1;
                let ratio = contrast(&line, &backdrop);
                if ratio < 3.0 {
                    let short = name.rsplit("kinds/").next().unwrap();
                    faint.push(format!(
                        "{short} [{theme}] {line} on {backdrop}: {ratio:.2}"
                    ));
                }
            }
        }
    }
    faint.dedup();
    assert!(measured > 100, "only {measured} lines measured");
    assert!(
        faint.is_empty(),
        "{} faint:\n{}",
        faint.len(),
        faint.join("\n")
    );
}
