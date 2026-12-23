use declart_core::render::Theme;
use wasm_bindgen::prelude::*;

/// Renders a TOML or JSON diagram declaration to SVG.
///
/// - `input`: TOML or JSON declaration string (auto-detected by leading `{`)
/// - `theme`: `"default"`, `"monochrome"`, `"accessible"`, or `"warm"` (unknown values fall back to `"default"`)
/// - `width`: optional canvas width in pixels (height scales proportionally)
/// - `transparent`: `Some(true)` leaves the backdrop unpainted so the page shows through
///
/// Returns the SVG string on success, or a `JsError` with a descriptive message on failure.
#[wasm_bindgen]
pub fn render(
    input: &str,
    theme: &str,
    width: Option<u32>,
    transparent: Option<bool>,
) -> Result<String, JsError> {
    let diagram = declart_core::parse_auto(input).map_err(|e| JsError::new(&e.to_string()))?;
    let t = backdrop(Theme::by_name(theme).clone(), transparent);
    declart_core::render_opts(&diagram, &t, width).map_err(|e| JsError::new(&e.to_string()))
}

fn backdrop(theme: Theme, transparent: Option<bool>) -> Theme {
    if transparent == Some(true) {
        theme.without_backdrop()
    } else {
        theme
    }
}

/// Renders a JSON diagram declaration to SVG with a named theme.
///
/// - `input`: JSON declaration string
/// - `theme`: `"default"`, `"monochrome"`, `"accessible"`, or `"warm"`
/// - `width`: optional canvas width in pixels
///
/// Returns the SVG string on success, or a `JsError` on failure.
#[wasm_bindgen]
pub fn render_json(
    input: &str,
    theme: &str,
    width: Option<u32>,
    transparent: Option<bool>,
) -> Result<String, JsError> {
    let diagram = declart_core::parse_json(input).map_err(|e| JsError::new(&e.to_string()))?;
    let t = backdrop(Theme::by_name(theme).clone(), transparent);
    declart_core::render_opts(&diagram, &t, width).map_err(|e| JsError::new(&e.to_string()))
}

/// Renders a TOML or JSON diagram declaration with a custom theme defined as a TOML string.
///
/// - `input`: TOML or JSON declaration string (auto-detected)
/// - `theme_toml`: TOML theme string (see [`Theme::from_toml`])
/// - `width`: optional canvas width in pixels
///
/// Returns the SVG string on success, or a `JsError` on parse/validation failure.
#[wasm_bindgen]
pub fn render_with_theme_toml(
    input: &str,
    theme_toml: &str,
    width: Option<u32>,
    transparent: Option<bool>,
) -> Result<String, JsError> {
    let diagram = declart_core::parse_auto(input).map_err(|e| JsError::new(&e.to_string()))?;
    let theme = backdrop(
        Theme::from_toml(theme_toml).map_err(|e| JsError::new(&e.to_string()))?,
        transparent,
    );
    declart_core::render_opts(&diagram, &theme, width).map_err(|e| JsError::new(&e.to_string()))
}

/// Renders a TOML or JSON diagram declaration to SVG and reports what the engine changed to make the
/// labels fit.
///
/// Returns a JSON string `{"svg": "...", "warnings": [{"code", "label", "message", "hint"}]}`.
/// `code` is `label_truncated` (text is missing from the picture) `label_shrunk` (set smaller)
/// or `label_split` (a word broken across lines);
/// an empty `warnings` list means every label is in the picture as declared.
#[wasm_bindgen]
pub fn render_detailed(
    input: &str,
    theme: &str,
    width: Option<u32>,
    transparent: Option<bool>,
) -> Result<String, JsError> {
    let diagram = declart_core::parse_auto(input).map_err(|e| JsError::new(&e.to_string()))?;
    let t = backdrop(Theme::by_name(theme).clone(), transparent);
    let (svg, warnings) = declart_core::render_diagnosed(&diagram, &t, width)
        .map_err(|e| JsError::new(&e.to_string()))?;
    serde_json::to_string(&serde_json::json!({ "svg": svg, "warnings": warnings }))
        .map_err(|e| JsError::new(&e.to_string()))
}

/// Validates a TOML or JSON diagram declaration without rendering.
///
/// Returns `Ok(())` if valid, or a `JsError` with the parse/validation error message.
#[wasm_bindgen]
pub fn validate(input: &str) -> Result<(), JsError> {
    declart_core::parse_auto(input)
        .map(|_| ())
        .map_err(|e| JsError::new(&e.to_string()))
}

/// Returns a one-paragraph text equivalent of a TOML or JSON declaration — the same text the
/// rendered SVG carries as `<desc>`. Use it as `alt` when the SVG is shown through `<img>`.
///
/// Returns a `JsError` with the parse/validation error message when the declaration is invalid.
#[wasm_bindgen]
pub fn describe(input: &str) -> Result<String, JsError> {
    declart_core::parse_auto(input)
        .map(|d| declart_core::describe(&d))
        .map_err(|e| JsError::new(&e.to_string()))
}

/// Reports how long a label can be in each place it goes in `kind` for `view` (omitted: the kind's
/// first view), measured with the same diagnostics `render_detailed` returns.
///
/// Returns a JSON string `[{"path", "reference", "hangul": {"unchanged", "whole"}, "ascii": {...}}]`.
/// A capacity is the longest label in characters (no spaces) before it is set smaller or wrapped
/// (`unchanged`) and before it is cut short with "…" (`whole`); `null` means the engine reports
/// nothing for that slot up to 120 characters.
#[wasm_bindgen]
pub fn limits(kind: &str, view: Option<String>) -> Result<String, JsError> {
    let slots =
        declart_core::limits(kind, view.as_deref()).map_err(|e| JsError::new(&e.to_string()))?;
    serde_json::to_string(&slots).map_err(|e| JsError::new(&e.to_string()))
}

/// Reports what a declaration of `kind` may contain, for `view` (omitted: the schema a declaration
/// without a `view` is read by).
///
/// Returns a JSON string `{"kind", "view", "views", "default_view", "fields", "collections",
/// "rules"}`: `fields` and each collection's `fields` are `{"name", "type", "required", "values"?,
/// "note"?}`, a collection is `{"name", "min", "max", "fields"}` (`max` is `null` for no limit), and
/// `rules` are the conditions that do not fit a field, in words.
#[wasm_bindgen]
pub fn schema(kind: &str, view: Option<String>) -> Result<String, JsError> {
    let schema =
        declart_core::schema(kind, view.as_deref()).map_err(|e| JsError::new(&e.to_string()))?;
    serde_json::to_string(&schema).map_err(|e| JsError::new(&e.to_string()))
}

/// Returns a comma-separated list of supported theme names.
#[wasm_bindgen]
pub fn themes() -> String {
    Theme::names().join(",")
}

/// Returns a comma-separated list of supported diagram kind names.
#[wasm_bindgen]
pub fn kinds() -> String {
    declart_core::KINDS.join(",")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn render_valid_pyramid() {
        let input = "kind = \"tier\"\n[[items]]\nlabel = \"Top\"\n[[items]]\nlabel = \"Bottom\"\n";
        let svg = render(input, "default", None, None).unwrap();
        assert!(svg.contains("<svg"), "expected SVG output");
        assert!(svg.contains("Top"), "SVG should contain label text");
    }

    #[test]
    fn render_with_width() {
        let input = "kind = \"tier\"\n[[items]]\nlabel = \"Top\"\n[[items]]\nlabel = \"Bottom\"\n";
        let svg = render(input, "default", Some(400), None).unwrap();
        assert!(svg.contains("width=\"400\""), "expected width=400 in SVG");
    }

    #[test]
    fn render_unknown_theme_falls_back() {
        let input = "kind = \"tier\"\n[[items]]\nlabel = \"Top\"\n[[items]]\nlabel = \"Bottom\"\n";
        let svg = render(input, "nonexistent", None, None).unwrap();
        assert!(svg.contains("<svg"));
    }

    #[test]
    fn describe_matches_the_svg_desc() {
        let input = "kind = \"flow\"
[[items]]
label = \"Upload\"
[[items]]
label = \"Index\"
";
        let text = describe(input).unwrap();
        assert_eq!(text, "Process: Upload → Index.");
        let svg = render(input, "default", None, None).unwrap();
        assert!(svg.contains(&format!("<desc>{text}</desc>")), "{svg}");
        assert!(svg.contains("role=\"img\""));
    }

    #[test]
    fn validate_valid_input() {
        let input = "kind = \"flow\"\n[[items]]\nlabel = \"Item\"\n";
        assert!(validate(input).is_ok());
    }

    #[test]
    fn validate_rejects_unknown_kind() {
        // Test core parse logic; JsError wrapping is tested only on wasm32
        let input = r#"kind = "unknown_kind"
"#;
        assert!(declart_core::parse(input).is_err());
    }

    #[test]
    fn themes_returns_nonempty() {
        assert!(!themes().is_empty());
    }

    #[test]
    fn render_with_theme_toml_valid() {
        let diagram =
            "kind = \"tier\"\n[[items]]\nlabel = \"Top\"\n[[items]]\nlabel = \"Bottom\"\n";
        let theme = r##"
[colors]
apex       = "#003087"
base       = "#B8D0E8"
background = "#FFFFFF"
on_dark    = "#FFFFFF"
on_light   = "#003087"
title      = "#003087"
"##;
        let svg = render_with_theme_toml(diagram, theme, None, None).unwrap();
        assert!(svg.contains("<svg"));
        assert!(svg.contains("#003087"));
    }

    #[test]
    fn render_with_theme_toml_invalid_theme() {
        let result = declart_core::render::Theme::from_toml("not valid toml ???");
        assert!(result.is_err(), "invalid theme TOML should be rejected");
    }

    #[test]
    fn kinds_returns_all_supported() {
        let k = kinds();
        assert!(k.contains("flow"));
        assert!(k.contains("tier"));
        assert!(k.contains("hierarchy"));
        assert!(k.contains("timeline"));
        assert!(k.contains("comparison"));
        assert!(k.contains("state"));
    }

    #[test]
    fn render_json_valid_pyramid() {
        let input = r#"{"kind":"tier","items":[{"label":"Top"},{"label":"Bottom"}]}"#;
        let svg = render_json(input, "default", None, None).unwrap();
        assert!(svg.contains("<svg"));
        assert!(svg.contains("Top"));
    }

    #[test]
    fn render_json_rejects_invalid() {
        let result = declart_core::parse_json(r#"{"kind":"unknown_kind"}"#);
        assert!(result.is_err());
    }

    #[test]
    fn render_auto_detects_json() {
        let json = r#"{"kind":"flow","items":[{"label":"A"},{"label":"B"}]}"#;
        let svg = render(json, "default", None, None).unwrap();
        assert!(svg.contains("<svg"));
    }
    #[test]
    fn transparent_leaves_the_backdrop_unpainted() {
        let input = "kind = \"flow\"\n[[items]]\nlabel = \"A\"\n";
        let opaque = render(input, "dark", None, None).unwrap();
        assert!(
            opaque.contains("<rect width=\"100%\" height=\"100%\" fill=\"#121A24\"/>"),
            "{opaque}"
        );
        let clear = render(input, "dark", None, Some(true)).unwrap();
        assert!(!clear.contains("height=\"100%\""), "{clear}");
        assert!(themes().split(',').any(|t| t == "dark"));
    }
}
