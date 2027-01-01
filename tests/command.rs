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

/// How many duplicates a run reports.
fn groups(root: &Path, arguments: &[&str]) -> usize {
    let (_, json) = dry(root, &[&["--json"], arguments].concat());
    serde_json::from_str::<Vec<serde_json::Value>>(&json)
        .unwrap()
        .len()
}

fn configure(root: &Path, manifest: &str) {
    std::fs::write(root.join("Cargo.toml"), manifest).unwrap();
}

#[test]
fn settings_in_the_manifest_apply_and_flags_override_them() {
    let root = package(
        "settings",
        &[("src/a.rs", function("a")), ("src/b.rs", function("b"))],
    );
    configure(&root, "[package.metadata.dry]\nmin-size = 200\n");
    assert_eq!(groups(&root, &[]), 0);
    assert_eq!(groups(&root, &["--min-size", "45"]), 1);
    configure(&root, "[package.metadata.dry]\nmax-file-bytes = 50\n");
    assert_eq!(groups(&root, &[]), 0);
    assert_eq!(groups(&root, &["--max-file-bytes", "5000"]), 1);
}

#[test]
fn excluded_paths_are_relative_to_the_manifest() {
    let root = package(
        "exclude",
        &[("src/a.rs", function("a")), ("src/gen/b.rs", function("b"))],
    );
    assert_eq!(groups(&root, &[]), 1);
    assert_eq!(groups(&root, &["--exclude", "gen/"]), 0);
    configure(&root, "[package.metadata.dry]\nexclude = [\"/src/gen/\"]\n");
    assert_eq!(groups(&root, &[]), 0);
    assert_eq!(groups(&root.join("src"), &[]), 0);
    assert_eq!(groups(&root.join("src"), &["../src/a.rs", "gen/b.rs"]), 0);
    configure(
        &root,
        "[package.metadata.dry]\nexclude = [\"src/*\", \"!src/gen\", \"!src/a.rs\"]\n",
    );
    assert_eq!(groups(&root, &[]), 1);
}

#[test]
fn test_folders_can_be_included() {
    let root = package(
        "tests_on",
        &[("src/a.rs", function("a")), ("tests/b.rs", function("b"))],
    );
    assert_eq!(groups(&root, &["--tests"]), 1);
    configure(&root, "[package.metadata.dry]\ntests = true\n");
    assert_eq!(groups(&root, &[]), 1);
    assert_eq!(groups(&root, &["--tests=false"]), 0);
}

#[test]
fn members_use_workspace_settings_unless_they_have_their_own() {
    let files = [
        ("one/src/a.rs", function("a")),
        ("one/src/b.rs", function("b")),
    ];
    let root = package("workspace", &files);
    configure(&root, "[workspace.metadata.dry]\nmin-size = 200\n");
    let member = root.join("one");
    configure(&member, "[package]\nname = \"one\"\n");
    assert_eq!(groups(&member, &[]), 0);
    configure(&member, "[package.metadata.dry]\nmin-size = 45\n");
    assert_eq!(groups(&member, &[]), 1);
    assert_eq!(groups(&root, &[]), 0);
}

#[test]
fn a_misspelled_setting_stops_the_run() {
    let root = package("misspelled", &[]);
    configure(&root, "[package.metadata.dry]\nignore = [\"src\"]\n");
    let (output, _) = dry(&root, &[]);
    assert_eq!(output.status.code(), Some(2));
    let message = String::from_utf8(output.stderr).unwrap();
    assert!(message.contains("unknown field `ignore`"), "{message}");
}

#[test]
fn a_number_of_groups_can_be_allowed() {
    let other = |name: &str| function(name).replace("[1,", "[0,");
    let files = [
        ("src/a.rs", function("a") + &other("b")),
        ("src/c.rs", function("c") + &other("d")),
    ];
    let root = package("allowed", &files);
    let run = |arguments: &[&str]| {
        let (output, _) = dry(&root, arguments);
        (
            output.status.code(),
            String::from_utf8(output.stderr).unwrap(),
        )
    };
    assert_eq!(run(&[]), (Some(1), String::new()));
    configure(&root, "[package.metadata.dry]\nmax-groups = 2\n");
    assert_eq!(run(&[]), (Some(0), String::new()));
    let (code, message) = run(&["--max-groups", "1"]);
    assert_eq!(code, Some(1));
    assert!(
        message.contains("2 groups of duplicates, but max-groups is 1"),
        "{message}"
    );
    let (code, message) = run(&["--max-groups", "5"]);
    assert_eq!(code, Some(0));
    assert!(message.contains("can be lowered to 2"), "{message}");
}

#[test]
fn ignored_elements_are_left_out() {
    let root = package("ignored", &[("src/a.rs", function("a"))]);
    let found = |text: String| {
        std::fs::write(root.join("src/b.rs"), text).unwrap();
        groups(&root, &[])
    };
    let b = function("b");
    assert_eq!(found(b.clone()), 1);
    assert_eq!(found(format!("// dry:ignore\n{b}")), 0);
    assert_eq!(
        found(format!(
            "// dry:ignore: on purpose\n/// Docs.\n#[inline]\n{b}"
        )),
        0
    );
    assert_eq!(found(format!("#[inline]\n// dry:ignore\n{b}")), 0);
    assert_eq!(
        found(b.replace("{ let", "{\n    // dry:ignore\n    let")),
        0
    );
    // Only the next element is ignored, and only by a comment of its own.
    assert_eq!(found(format!("// dry:ignore\nfn c() {{}}\n{b}")), 1);
    assert_eq!(found(format!("fn c() {{}} // dry:ignore\n{b}")), 1);
    assert_eq!(found(format!("// dry:ignored\n{b}")), 1);
    // Two other copies are still duplicates.
    assert_eq!(found(format!("// dry:ignore\n{b}{}", function("c"))), 1);
}

#[test]
fn an_ignored_statement_can_end_with_a_separate_semicolon() {
    let code = |name: &str, comment: &str| {
        let block = function(name);
        let block = &block[block.find('{').unwrap()..];
        format!(
            "fn {name}() {{\n{comment}    if x {};\n}}\n",
            block.trim_end()
        )
    };
    let root = package(
        "semicolon",
        &[("src/a.rs", code("a", "")), ("src/b.rs", code("b", ""))],
    );
    assert_eq!(groups(&root, &[]), 1);
    std::fs::write(root.join("src/b.rs"), code("b", "    // dry:ignore\n")).unwrap();
    assert_eq!(groups(&root, &[]), 0);
}
