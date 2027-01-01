//! Finds and reads the files to analyse.

use std::path::{Path, PathBuf};

use ignore::WalkBuilder;
use ignore::gitignore::{Gitignore, GitignoreBuilder};
use rayon::prelude::*;

use crate::tree::SourceFile;

/// Files of this size or larger are left out by default.
pub const DEFAULT_MAX_FILE_BYTES: u64 = 100 * 1024;

/// Which of the found files to leave out.
pub struct Filter {
    /// Whether to analyse the `tests` and `benches` folders of packages.
    pub tests: bool,
    /// Files of this size or larger are left out.
    pub max_file_bytes: u64,
    excluded: Vec<Gitignore>,
}

impl Default for Filter {
    fn default() -> Self {
        Self {
            tests: false,
            max_file_bytes: DEFAULT_MAX_FILE_BYTES,
            excluded: Vec::new(),
        }
    }
}

impl Filter {
    /// Leaves out what matches `patterns`, in `.gitignore` syntax and relative to `root`.
    ///
    /// # Errors
    /// If `root` does not exist or a pattern is not valid.
    pub fn exclude(&mut self, root: &Path, patterns: &[String]) -> Result<(), String> {
        if patterns.is_empty() {
            return Ok(());
        }
        let root = root
            .canonicalize()
            .map_err(|e| format!("{}: {e}", root.display()))?;
        let mut builder = GitignoreBuilder::new(&root);
        for pattern in patterns {
            builder
                .add_line(None, pattern)
                .map_err(|e| format!("exclude: {e}"))?;
        }
        self.excluded
            .push(builder.build().map_err(|e| format!("exclude: {e}"))?);
        Ok(())
    }

    fn is_excluded(&self, path: &Path) -> bool {
        if self.excluded.is_empty() {
            return false;
        }
        let Ok(path) = path.canonicalize() else {
            return false;
        };
        self.excluded.iter().any(|patterns| {
            path.starts_with(patterns.path())
                && patterns
                    .matched_path_or_any_parents(&path, false)
                    .is_ignore()
        })
    }
}

/// Result of [`load`].
pub struct Loaded {
    pub files: Vec<SourceFile>,
    /// Problems with single files or folders, which were left out.
    pub errors: Vec<String>,
}

/// Parses all Rust files under `paths` that pass the filter. Hidden files, build output and what
/// `.gitignore` excludes are left out too.
#[must_use]
pub fn load(paths: &[PathBuf], filter: &Filter) -> Loaded {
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
        found.par_iter().map(|path| read(path, filter)).collect();
    let mut files = Vec::new();
    for result in read {
        match result {
            Ok(file) => files.extend(file),
            Err(error) => errors.push(error),
        }
    }
    Loaded { files, errors }
}

fn read(path: &Path, filter: &Filter) -> Result<Option<SourceFile>, String> {
    let shown = path.strip_prefix(".").unwrap_or(path).display().to_string();
    let size = std::fs::metadata(path)
        .map_err(|e| format!("{shown}: {e}"))?
        .len();
    if size >= filter.max_file_bytes
        || (!filter.tests && in_test_folder(path))
        || filter.is_excluded(path)
    {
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
