//! Finds and reads the files to analyse.

use std::collections::HashMap;
use std::fs::Metadata;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::SystemTime;

use ignore::WalkBuilder;
use ignore::gitignore::{Gitignore, GitignoreBuilder};
use rayon::prelude::*;

use crate::config::Config;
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

    /// Takes the settings of a project.
    ///
    /// # Errors
    /// If a pattern in `exclude` is not valid.
    pub fn from_config(config: &Config) -> Result<Self, String> {
        let mut filter = Self::default();
        filter.tests = config.tests.unwrap_or(filter.tests);
        filter.max_file_bytes = config.max_file_bytes.unwrap_or(filter.max_file_bytes);
        filter.exclude(&config.root, &config.exclude)?;
        Ok(filter)
    }

    fn accepts(&self, path: &Path, size: u64) -> bool {
        size < self.max_file_bytes
            && (self.tests || !in_test_folder(path))
            && !self.is_excluded(path)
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
    let (found, mut errors) = find_files(paths);
    let read: Vec<Result<Option<SourceFile>, String>> = found
        .par_iter()
        .map(|path| {
            if !filter.accepts(path, metadata(path)?.len()) {
                return Ok(None);
            }
            let shown = path.strip_prefix(".").unwrap_or(path).display().to_string();
            Ok(Some(SourceFile::parse(shown, read(path)?)))
        })
        .collect();
    let mut files = Vec::new();
    for result in read {
        match result {
            Ok(file) => files.extend(file),
            Err(error) => errors.push(error),
        }
    }
    Loaded { files, errors }
}

/// Parsed files by path, to parse only what changed since the last time.
#[derive(Default)]
pub(crate) struct Cache {
    files: HashMap<PathBuf, Cached>,
    /// Smaller elements are missing in the files.
    min_size: usize,
}

struct Cached {
    /// Time of the last change and size on disk. `None` if the text came from an editor.
    version: Option<(SystemTime, u64)>,
    file: Arc<SourceFile>,
}

impl Cache {
    /// Like [`load`], but texts in `open` take the place of those on disk, files that cannot be read
    /// are left out, and so are elements smaller than `min_size`.
    pub(crate) fn load(
        &mut self,
        root: &Path,
        filter: &Filter,
        min_size: usize,
        open: &HashMap<PathBuf, String>,
    ) -> Vec<Arc<SourceFile>> {
        if self.min_size != min_size {
            self.files.clear();
            self.min_size = min_size;
        }
        let old = &self.files;
        let (found, _) = find_files(&[root.to_owned()]);
        self.files = found
            .into_par_iter()
            .filter_map(|path| {
                let metadata = metadata(&path).ok()?;
                let text = open.get(&path);
                let size = text.map_or(metadata.len(), |text| text.len() as u64);
                if !filter.accepts(&path, size) {
                    return None;
                }
                let version = match text {
                    Some(_) => None,
                    None => Some((metadata.modified().ok()?, size)),
                };
                let unchanged = old.get(&path).filter(|cached| match text {
                    Some(text) => cached.file.text == *text,
                    None => cached.version == version,
                });
                let file = match unchanged {
                    Some(cached) => Arc::clone(&cached.file),
                    None => {
                        let text = text.cloned().or_else(|| read(&path).ok())?;
                        let mut file = SourceFile::parse(path.display().to_string(), text);
                        file.prune(min_size);
                        Arc::new(file)
                    }
                };
                Some((path, Cached { version, file }))
            })
            .collect();
        let mut files: Vec<_> = self
            .files
            .values()
            .map(|cached| Arc::clone(&cached.file))
            .collect();
        files.sort_by(|a, b| a.path.cmp(&b.path));
        files
    }
}

/// All Rust files under `paths`, and the problems on the way.
fn find_files(paths: &[PathBuf]) -> (Vec<PathBuf>, Vec<String>) {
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
    (found, errors)
}

fn metadata(path: &Path) -> Result<Metadata, String> {
    std::fs::metadata(path).map_err(|e| format!("{}: {e}", path.display()))
}

fn read(path: &Path) -> Result<String, String> {
    std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))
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
