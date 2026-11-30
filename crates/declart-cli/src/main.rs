use anyhow::{Context, Result};
use clap::{Parser, Subcommand};
use declart_core::render::Theme;
use declart_core::{Diagram, HierarchyView};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

#[derive(Parser)]
#[command(
    name = "declart",
    version,
    about = "Declare what to show. The engine decides how it looks."
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Render a diagram declaration to SVG or PNG
    Render {
        /// Input TOML or JSON file
        input: PathBuf,
        /// Output file [default: input with format extension]
        #[arg(short, long)]
        output: Option<PathBuf>,
        /// Theme to use for rendering [default, monochrome, accessible, warm, dark]
        #[arg(long, default_value = "default")]
        theme: String,
        /// Override canvas width in pixels (height scales proportionally)
        #[arg(long)]
        width: Option<u32>,
        /// Leave the backdrop unpainted so the page shows through
        #[arg(long)]
        transparent: bool,
        /// Output format [svg, png]
        #[arg(long, default_value = "svg")]
        format: String,
        /// Write output to stdout instead of file
        #[arg(long)]
        stdout: bool,
        /// Fail, and write nothing, when a label would be cut short with "…"
        #[arg(long)]
        strict: bool,
    },
    /// Validate a diagram declaration without rendering
    Validate {
        /// Input TOML or JSON file
        input: PathBuf,
        /// Also fail when a label would be cut short with "…"
        #[arg(long)]
        strict: bool,
    },
    /// Show how long a label can be in each place it goes in a diagram kind
    Limits {
        /// Diagram kind: flow, tier, hierarchy, timeline, matrix, hub_spoke, venn, comparison, state
        kind: String,
        /// View of the kind [default: the kind's first view]
        #[arg(long)]
        view: Option<String>,
    },
    /// Show what a declaration of a diagram kind may contain: fields, values, counts and rules
    Schema {
        /// Diagram kind: flow, tier, hierarchy, timeline, matrix, hub_spoke, venn, comparison, state
        kind: String,
        /// View of the kind [default: what a declaration without `view` is read as]
        #[arg(long)]
        view: Option<String>,
    },
    /// Print a starter TOML declaration for a diagram kind
    Init {
        /// Diagram kind: flow, tier, hierarchy, timeline, matrix, hub_spoke, venn, comparison, state
        kind: String,
    },
    /// Watch a file and re-render on every change
    Watch {
        /// Input TOML or JSON file
        input: PathBuf,
        /// Output file [default: input with format extension]
        #[arg(short, long)]
        output: Option<PathBuf>,
        /// Theme to use for rendering [default, monochrome, accessible, warm, dark]
        #[arg(long, default_value = "default")]
        theme: String,
        /// Override canvas width in pixels (height scales proportionally)
        #[arg(long)]
        width: Option<u32>,
        /// Leave the backdrop unpainted so the page shows through
        #[arg(long)]
        transparent: bool,
        /// Output format [svg, png]
        #[arg(long, default_value = "svg")]
        format: String,
    },
}

fn main() {
    if let Err(e) = run() {
        eprintln!("error: {e:#}");
        std::process::exit(1);
    }
}

fn run() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Render {
            input,
            output,
            theme: theme_name,
            width,
            transparent,
            format,
            stdout,
            strict,
        } => {
            let theme = resolve_theme(&theme_name, transparent)?;
            let content = fs::read_to_string(&input)
                .with_context(|| format!("failed to read {}", input.display()))?;
            let diagram = declart_core::parse_auto(&content)
                .with_context(|| format!("invalid declaration: {}", input.display()))?;
            warn_hierarchy_auto_view(&diagram, &content);
            if strict {
                require_labels_fit(&diagram, &theme, &input)?;
            }
            let bytes = render_to_bytes(&diagram, &theme, width, &format)?;
            if stdout {
                std::io::stdout().write_all(&bytes)?;
            } else {
                let ext = if format == "png" { "png" } else { "svg" };
                let out_path = output.unwrap_or_else(|| input.with_extension(ext));
                fs::write(&out_path, &bytes)
                    .with_context(|| format!("failed to write {}", out_path.display()))?;
            }
        }
        Commands::Validate { input, strict } => {
            let content = fs::read_to_string(&input)
                .with_context(|| format!("failed to read {}", input.display()))?;
            let diagram = declart_core::parse_auto(&content)
                .with_context(|| format!("invalid declaration: {}", input.display()))?;
            warn_hierarchy_auto_view(&diagram, &content);
            if strict {
                require_labels_fit(&diagram, &resolve_theme("default", false)?, &input)?;
            }
        }
        Commands::Limits { kind, view } => {
            let slots = declart_core::limits(&kind, view.as_deref())?;
            let shown = |n: Option<usize>| n.map_or("-".to_string(), |n| n.to_string());
            println!("label length in characters, written without spaces");
            println!(
                "  unchanged = shown at the usual size on one line · whole = shown without \"…\""
            );
            println!("  - = the engine reports nothing for that slot, which does not mean any length fits");
            println!();
            println!(
                "{:<28} {:<22} {:>12} {:>12}",
                "slot", "measured in", "hangul", "ascii"
            );
            for s in slots {
                println!(
                    "{:<28} {:<22} {:>12} {:>12}",
                    s.path,
                    s.reference,
                    format!("{} / {}", shown(s.hangul.unchanged), shown(s.hangul.whole)),
                    format!("{} / {}", shown(s.ascii.unchanged), shown(s.ascii.whole)),
                );
            }
        }
        Commands::Schema { kind, view } => {
            print_schema(&declart_core::schema(&kind, view.as_deref())?);
        }
        Commands::Init { kind } => {
            let template = init_template(&kind).with_context(|| {
                format!(
                    "unknown kind `{}`\n  = hint: Available kinds: {}",
                    kind,
                    declart_core::KINDS.join(", ")
                )
            })?;
            print!("{}", template);
        }
        Commands::Watch {
            input,
            output,
            theme: theme_name,
            width,
            transparent,
            format,
        } => {
            let theme = resolve_theme(&theme_name, transparent)?;
            let ext = if format == "png" { "png" } else { "svg" };
            let out_path = output.unwrap_or_else(|| input.with_extension(ext));

            // Initial render
            render_bytes(&input, &theme, width, &format).and_then(|bytes| {
                fs::write(&out_path, &bytes)
                    .with_context(|| format!("failed to write {}", out_path.display()))
            })?;

            eprintln!("[declart] watching {} ...", input.display());
            eprintln!("[declart] output  → {}", out_path.display());
            eprintln!("[declart] (press Ctrl+C to stop)");

            use notify::{EventKind, RecursiveMode, Watcher};
            use std::sync::mpsc;

            let (tx, rx) = mpsc::channel();
            let mut watcher = notify::recommended_watcher(move |res| {
                let _ = tx.send(res);
            })?;
            watcher.watch(&input, RecursiveMode::NonRecursive)?;

            loop {
                match rx.recv() {
                    Ok(Ok(event)) => {
                        if !matches!(event.kind, EventKind::Modify(_) | EventKind::Create(_)) {
                            continue;
                        }
                        // Drain rapid follow-up events (debounce)
                        std::thread::sleep(std::time::Duration::from_millis(50));
                        while rx.try_recv().is_ok() {}

                        eprint!("[declart] rebuilding ...");
                        match render_bytes(&input, &theme, width, &format).and_then(|bytes| {
                            fs::write(&out_path, &bytes)
                                .with_context(|| format!("failed to write {}", out_path.display()))
                        }) {
                            Ok(()) => eprintln!(" ok"),
                            Err(e) => eprintln!("\n[declart] error: {e:#}"),
                        }
                    }
                    Ok(Err(e)) => eprintln!("[declart] watcher error: {e}"),
                    Err(_) => break,
                }
            }
        }
    }

    Ok(())
}

/// Fails when the engine would cut a label short with "…" — text missing from the picture. A label
/// only set smaller is not an error (nothing is missing), matching `validate(input, { strict: true })`
/// in the Node package.
fn require_labels_fit(diagram: &Diagram, theme: &Theme, input: &std::path::Path) -> Result<()> {
    let (_, diagnostics) = declart_core::render_diagnosed(diagram, theme, None)?;
    let cut: Vec<_> = diagnostics
        .iter()
        .filter(|d| d.code == declart_core::DiagnosticCode::LabelTruncated)
        .collect();
    if cut.is_empty() {
        return Ok(());
    }
    let lines: Vec<String> = cut
        .iter()
        .map(|d| format!("  {}\n  = hint: {}", d.message, d.hint))
        .collect();
    anyhow::bail!(
        "{} label(s) would be cut short in {}\n{}",
        cut.len(),
        input.display(),
        lines.join("\n")
    )
}

fn render_to_bytes(
    diagram: &Diagram,
    theme: &Theme,
    width: Option<u32>,
    format: &str,
) -> Result<Vec<u8>> {
    let svg = declart_core::render_opts(diagram, theme, width)?;
    match format {
        "svg" => Ok(svg.into_bytes()),
        "png" => svg_to_png(&svg),
        other => anyhow::bail!(
            "unknown format `{}`\n  = hint: Available formats: svg, png",
            other
        ),
    }
}

fn render_bytes(input: &Path, theme: &Theme, width: Option<u32>, format: &str) -> Result<Vec<u8>> {
    let content =
        fs::read_to_string(input).with_context(|| format!("failed to read {}", input.display()))?;
    let model = declart_core::parse_auto(&content)
        .with_context(|| format!("invalid declaration: {}", input.display()))?;
    render_to_bytes(&model, theme, width, format)
}

fn svg_to_png(svg_str: &str) -> Result<Vec<u8>> {
    use resvg::{tiny_skia, usvg};
    let mut opts = usvg::Options::default();
    opts.fontdb_mut().load_system_fonts();
    let tree = usvg::Tree::from_str(svg_str, &opts)?;
    let size = tree.size().to_int_size();
    let mut pixmap = tiny_skia::Pixmap::new(size.width(), size.height())
        .ok_or_else(|| anyhow::anyhow!("zero-size canvas"))?;
    resvg::render(
        &tree,
        tiny_skia::Transform::identity(),
        &mut pixmap.as_mut(),
    );
    Ok(pixmap.encode_png()?)
}

fn resolve_theme(name: &str, transparent: bool) -> Result<Theme> {
    let theme = named_or_file_theme(name)?;
    Ok(if transparent {
        theme.without_backdrop()
    } else {
        theme
    })
}

fn named_or_file_theme(name: &str) -> Result<Theme> {
    // If the value looks like a file path, load it as a custom theme TOML
    if name.contains('/') || name.contains('\\') || name.ends_with(".toml") {
        let toml_str = fs::read_to_string(name)
            .with_context(|| format!("failed to read theme file `{name}`"))?;
        return Theme::from_toml(&toml_str).with_context(|| format!("invalid theme file `{name}`"));
    }
    if Theme::names().contains(&name) {
        return Ok(Theme::by_name(name).clone());
    }
    anyhow::bail!(
        "unknown theme `{}`\n  = hint: Available themes: {}, or a path to a .toml theme file",
        name,
        Theme::names().join(", ")
    )
}

fn print_schema(s: &declart_core::Schema) {
    match &s.view {
        Some(view) => println!("{} · view {view}", s.kind),
        None => println!("{}", s.kind),
    }
    if !s.views.is_empty() {
        let default = s
            .default_view
            .map_or("the content decides, see the rules".to_string(), |v| {
                format!("`{v}`")
            });
        println!("views: {} · without `view`: {default}", s.views.join(", "));
    }
    println!();
    println!("fields");
    print_fields(&s.fields);
    for c in &s.collections {
        let count = match (c.min, c.max) {
            (min, Some(max)) if min == max => format!("exactly {min}"),
            (min, Some(max)) => format!("{min} to {max}"),
            (0, None) => "any number".to_string(),
            (min, None) => format!("{min} or more"),
        };
        println!();
        println!("{}[]  ({count})", c.name);
        print_fields(&c.fields);
    }
    if !s.rules.is_empty() {
        println!();
        println!("rules");
        for rule in &s.rules {
            println!("  - {rule}");
        }
    }
}

fn print_fields(fields: &[declart_core::Field]) {
    for f in fields {
        let mut detail = if f.values.is_empty() {
            String::new()
        } else {
            f.values.join(" | ")
        };
        if let Some(note) = f.note {
            if !detail.is_empty() {
                detail.push_str(" — ");
            }
            detail.push_str(note);
        }
        let line = format!(
            "  {:<12} {:<9} {:<9} {detail}",
            f.name,
            f.ty.as_str(),
            if f.required { "required" } else { "optional" }
        );
        println!("{}", line.trim_end());
    }
}

fn init_template(kind: &str) -> Option<&'static str> {
    match kind {
        "flow" => Some(
            r#"kind = "flow"
title = "My Process"

[[items]]
label = "Step 1"

[[items]]
label = "Step 2"

[[items]]
label = "Step 3"
"#,
        ),
        "tier" => Some(
            r#"kind = "tier"
title = "My Tiers"

[[items]]
label = "Top"

[[items]]
label = "Middle"

[[items]]
label = "Bottom"
"#,
        ),
        "hierarchy" => Some(
            r#"kind = "hierarchy"
title = "My Org Chart"

[[nodes]]
label = "CEO"

[[nodes]]
label = "CTO"
parent = "CEO"

[[nodes]]
label = "CFO"
parent = "CEO"
"#,
        ),
        "matrix" => Some(
            r#"kind = "matrix"
title = "My Matrix"
x_axis = "Importance"
y_axis = "Urgency"
x_low = "Low"
x_high = "High"
y_low = "Low"
y_high = "High"

[[quadrants]]
label = "Do First"

[[quadrants]]
label = "Schedule"

[[quadrants]]
label = "Delegate"

[[quadrants]]
label = "Eliminate"
"#,
        ),
        "hub_spoke" => Some(
            r#"kind = "hub_spoke"
title = "My Hub"

center = "Central Concept"

[[spokes]]
label = "Topic A"

[[spokes]]
label = "Topic B"

[[spokes]]
label = "Topic C"
"#,
        ),
        "venn" => Some(
            r#"kind = "venn"
title = "My Venn"

[[sets]]
label = "Group A"

[[sets]]
label = "Group B"

[[intersections]]
sets = ["Group A", "Group B"]
label = "Both"
"#,
        ),
        "timeline" => Some(
            r#"kind = "timeline"
title = "My Timeline"

[[events]]
date = "2024-01-01"
label = "Start"

[[events]]
start = "2024-02"
end = "2024-05"
label = "Build phase"

[[events]]
date = "2024-06-01"
label = "Milestone"

[[events]]
date = "2024-12-31"
label = "End"
"#,
        ),
        "comparison" => Some(
            r#"kind = "comparison"
title = "My Comparison"

[[columns]]
label = "Criterion 1"

[[columns]]
label = "Criterion 2"

[[rows]]
label = "Option A"
"Criterion 1" = "★★★"
"Criterion 2" = "★★"

[[rows]]
label = "Option B"
"Criterion 1" = "★★"
"Criterion 2" = "★★★★"
"#,
        ),
        "state" => Some(
            r#"kind = "state"
title = "My Lifecycle"

[[states]]
id = "draft"
label = "Draft"
role = "initial"

[[states]]
id = "review"
label = "In Review"

[[states]]
id = "done"
label = "Published"
role = "terminal"

[[transitions]]
from = "draft"
to = "review"
trigger = "Submit"

[[transitions]]
from = "review"
to = "draft"
trigger = "Changes requested"
type = "exception"

[[transitions]]
from = "review"
to = "done"
trigger = "Approve"
"#,
        ),
        "system" => Some(
            r#"kind = "system"
title = "My System"

[[groups]]
id = "backend"
label = "Backend"

[[nodes]]
id = "client"
label = "Client"
role = "actor"

[[nodes]]
id = "api"
label = "API"
group = "backend"

[[nodes]]
id = "db"
label = "Database"
group = "backend"
role = "store"

[[nodes]]
id = "queue"
label = "Job queue"
group = "backend"

[[links]]
from = "client"
to = "api"
label = "requests"

[[links]]
from = "api"
to = "db"

[[links]]
from = "api"
to = "queue"
label = "jobs"
relation = "indirect"
"#,
        ),
        _ => None,
    }
}

fn warn_hierarchy_auto_view(diagram: &Diagram, content: &str) {
    let Diagram::Hierarchy(h) = diagram else {
        return;
    };
    if has_explicit_view(content) {
        return;
    }
    let (view_name, root_count) = match h.view {
        HierarchyView::OrgChart => {
            let n = h.nodes.iter().filter(|n| n.parent.is_none()).count();
            ("org_chart", n)
        }
        HierarchyView::Fishbone => {
            let n = h.nodes.iter().filter(|n| n.parent.is_none()).count();
            ("fishbone", n)
        }
        HierarchyView::MindMap => return,
    };
    let plural = if root_count == 1 { "" } else { "s" };
    eprintln!(
        "warning: hierarchy view auto-selected: {view_name} ({root_count} root node{plural})"
    );
    eprintln!("  = hint: add `view = \"{view_name}\"` to make this explicit");
}

fn has_explicit_view(content: &str) -> bool {
    // Simple text scan: TOML `view = ` or JSON `"view":` or `"view" :`
    content.contains("view =") || content.contains("\"view\":") || content.contains("\"view\" :")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_kind_has_a_valid_init_template() {
        for kind in declart_core::KINDS {
            let template =
                init_template(kind).unwrap_or_else(|| panic!("no init template for `{kind}`"));
            declart_core::parse(template)
                .unwrap_or_else(|e| panic!("init template for `{kind}` is invalid: {e}"));
        }
    }
}
