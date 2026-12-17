//! The output file's extension decides the format when `--format` is not given.

use std::path::PathBuf;
use std::process::{Command, Output};

const FLOW: &str = "kind = \"flow\"\n[[items]]\nlabel = \"A\"\n[[items]]\nlabel = \"B\"\n";
const PNG_MAGIC: &[u8] = b"\x89PNG";

/// A directory of its own for each test, with the declaration in it.
fn scratch(test: &str) -> PathBuf {
    let dir =
        std::env::temp_dir().join(format!("declart-cli-format-{}-{test}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("a.toml"), FLOW).unwrap();
    dir
}

fn render(dir: &PathBuf, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_declart"))
        .current_dir(dir)
        .args(["render", "a.toml"])
        .args(args)
        .output()
        .expect("runs the declart binary")
}

#[test]
fn a_png_output_file_holds_a_png() {
    let dir = scratch("png");
    for name in ["out.png", "upper.PNG"] {
        assert!(render(&dir, &["-o", name]).status.success());
        assert!(
            std::fs::read(dir.join(name))
                .unwrap()
                .starts_with(PNG_MAGIC),
            "{name}"
        );
    }
}

#[test]
fn svg_is_written_for_svg_for_no_output_and_for_an_unknown_extension() {
    let dir = scratch("svg");
    assert!(render(&dir, &["-o", "out.svg"]).status.success());
    assert!(render(&dir, &[]).status.success());
    assert!(render(&dir, &["-o", "out.txt"]).status.success());
    for name in ["out.svg", "a.svg", "out.txt"] {
        assert!(
            std::fs::read(dir.join(name)).unwrap().starts_with(b"<svg"),
            "{name}"
        );
    }
}

#[test]
fn a_format_the_extension_denies_is_an_error_and_writes_nothing() {
    let dir = scratch("mismatch");
    let out = render(&dir, &["-o", "out.png", "--format", "svg"]);
    assert!(!out.status.success());
    let message = String::from_utf8_lossy(&out.stderr).into_owned();
    assert!(
        message.contains("out.png") && message.contains("hint"),
        "{message}"
    );
    assert!(!dir.join("out.png").exists());
}

#[test]
fn the_format_asked_for_is_used_without_an_output_file_and_on_stdout() {
    let dir = scratch("asked");
    assert!(render(&dir, &["--format", "png"]).status.success());
    assert!(std::fs::read(dir.join("a.png"))
        .unwrap()
        .starts_with(PNG_MAGIC));
    assert!(render(&dir, &["--format", "png", "--stdout"])
        .stdout
        .starts_with(PNG_MAGIC));
}
