//! Runs the command on small packages.

use std::path::Path;
use std::process::{Command, Output};

const BODY: &str = "{ let a = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, \
    21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40]; }\n";

fn package(name: &str, files: &[(&str, String)]) -> std::path::PathBuf {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    std::fs::create_dir_all(&root).unwrap();
    for (path, text) in files {
        let path = root.join(path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }
    std::fs::write(root.join("Cargo.toml"), "").unwrap();
    root
}

fn dry(root: &Path, arguments: &[&str]) -> (Output, String) {
    let output = Command::new(env!("CARGO_BIN_EXE_cargo-dry"))
        .args(arguments)
        .current_dir(root)
        .output()
        .unwrap();
    let text = String::from_utf8(output.stdout.clone()).unwrap();
    (output, text)
}

fn function(name: &str) -> String {
    format!("fn {name}() {BODY}")
}

#[test]
fn reports_duplicates_with_lines_and_exit_code() {
    let root = package(
        "found",
        &[
            ("src/a.rs", function("a")),
            ("src/b.rs", format!("\n{}", function("b"))),
        ],
    );
    let (output, text) = dry(&root, &["dry"]);
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(
        text,
        "Duplicated code, 2 places:\n  src/a.rs:1-1\n  src/b.rs:2-2\n1 groups, 2 places, 2 files analysed\n"
    );
    let (_, json) = dry(&root, &["--json"]);
    let json: serde_json::Value = serde_json::from_str(&json).unwrap();
    assert_eq!(json[0][1]["start_line"], 2);
}

#[test]
fn leaves_out_test_folders_and_large_files() {
    let large = |size: usize| {
        let code = function("large");
        format!("{code}//{}", "x".repeat(size - code.len() - 2))
    };
    let root = package(
        "left_out",
        &[
            ("src/a.rs", function("a")),
            ("src/b.rs", large(102_400)),
            ("tests/c.rs", function("c")),
            ("benches/d.rs", function("d")),
        ],
    );
    assert_eq!(dry(&root, &[]).0.status.code(), Some(0));
    std::fs::write(root.join("src/b.rs"), large(102_399)).unwrap();
    assert_eq!(dry(&root, &[]).0.status.code(), Some(1));
}

#[test]
fn a_missing_path_is_an_error() {
    let root = package("missing", &[]);
    assert_eq!(dry(&root, &["nowhere"]).0.status.code(), Some(2));
}
