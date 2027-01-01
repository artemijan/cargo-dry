//! Finds and reads the files to analyse.

use std::path::{Path, PathBuf};

use ignore::WalkBuilder;
use rayon::prelude::*;

use crate::tree::SourceFile;

/// Files of this size or larger are not analysed.
pub const MAX_FILE_BYTES: u64 = 100 * 1024;

/// Result of [`load`].
pub struct Loaded {
    pub files: Vec<SourceFile>,
    /// Problems with single files or folders, which were left out.
    pub errors: Vec<String>,
}

/// Parses all Rust files under `paths`, respecting `.gitignore`. A package's `tests` and `benches`
/// folders, hidden files and build output are left out.
#[must_use]
pub fn load(paths: &[PathBuf]) -> Loaded {
    let mut errors = Vec::new();
    let mut found = Vec::new();
    for path in paths {
        let walk = WalkBuilder::new(path)
            .filter_entry(|entry| !entry.path().join("CACHEDIR.TAG").is_file())
            .build();
        for entry in walk {
            match entry {
                Ok(entry) => {
                    let is_file = entry.file_type().is_some_and(|t| t.is_file());
                    if is_file && entry.path().extension().is_some_and(|e| e == "rs") {
                        found.push(entry.into_path());
                    }
                }
                Err(error) => errors.push(error.to_string()),
            }
        }
    }
    found.sort();
    found.dedup();

    let read: Vec<Result<Option<SourceFile>, String>> =
        found.par_iter().map(|path| read(path)).collect();
    let mut files = Vec::new();
    for result in read {
        match result {
            Ok(file) => files.extend(file),
            Err(error) => errors.push(error),
        }
    }
    Loaded { files, errors }
}

fn read(path: &Path) -> Result<Option<SourceFile>, String> {
    let shown = path.strip_prefix(".").unwrap_or(path).display().to_string();
    let size = std::fs::metadata(path)
        .map_err(|e| format!("{shown}: {e}"))?
        .len();
    if size >= MAX_FILE_BYTES || in_test_folder(path) {
        return Ok(None);
    }
    let text = std::fs::read_to_string(path).map_err(|e| format!("{shown}: {e}"))?;
    Ok(Some(SourceFile::parse(shown, text)))
}

/// Whether the file is under `tests` or `benches` next to a `Cargo.toml`.
fn in_test_folder(path: &Path) -> bool {
    let Ok(path) = std::path::absolute(path) else {
        return false;
    };
    path.ancestors().skip(1).any(|folder| {
        folder
            .file_name()
            .is_some_and(|name| name == "tests" || name == "benches")
            && folder
                .parent()
                .is_some_and(|package| package.join("Cargo.toml").is_file())
    })
}
