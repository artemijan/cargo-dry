//! Compares the results with what RustRover 2026.3.3 reported for the same files.

use std::collections::BTreeSet;
use std::path::Path;

use cargo_dry::{DEFAULT_MIN_SIZE, SourceFile, find, with_deep_stacks};

type Group = BTreeSet<(String, usize, usize)>;

fn expected(folder: &Path) -> BTreeSet<Group> {
    let json = std::fs::read_to_string(folder.join("expected.json")).unwrap();
    let groups: Vec<Vec<(String, usize, usize)>> =
        serde_json::from_str(&json).expect("a list of groups of [file, start, end]");
    groups
        .into_iter()
        .map(|group| group.into_iter().collect())
        .collect()
}

fn actual(folder: &Path) -> BTreeSet<Group> {
    let files: Vec<SourceFile> = std::fs::read_dir(folder)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|e| e == "rs"))
        .map(|path| {
            let name = path.file_name().unwrap().to_str().unwrap().to_owned();
            SourceFile::parse(name, std::fs::read_to_string(&path).unwrap())
        })
        .collect();
    find(&files, DEFAULT_MIN_SIZE)
        .iter()
        .map(|group| {
            group
                .iter()
                .map(|p| (files[p.file].path.clone(), p.start, p.end))
                .collect()
        })
        .collect()
}

#[test]
fn same_groups_as_rustrover() {
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
    let mut groups = 0;
    for entry in std::fs::read_dir(fixtures).unwrap() {
        let folder = entry.unwrap().path();
        let (expected, actual) = (expected(&folder), with_deep_stacks(|| actual(&folder)));
        let missing: Vec<_> = expected.difference(&actual).collect();
        let extra: Vec<_> = actual.difference(&expected).collect();
        assert!(
            missing.is_empty() && extra.is_empty(),
            "{}: missing {missing:#?}, extra {extra:#?}",
            folder.display()
        );
        groups += expected.len();
    }
    assert_eq!(groups, 1023);
}
