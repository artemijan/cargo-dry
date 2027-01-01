//! Settings from `[package.metadata.dry]` or `[workspace.metadata.dry]` in `Cargo.toml`.

use std::path::{Path, PathBuf};

use serde::Deserialize;

/// How an editor presents duplicates.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Severity {
    Warning,
    #[default]
    Info,
    Hint,
}

/// Settings of a project. Everything that is not set keeps its default.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case", deny_unknown_fields, default)]
pub struct Config {
    /// Smallest duplicate to report.
    pub min_size: Option<usize>,
    /// How many groups of duplicates are accepted.
    pub max_groups: Option<usize>,
    /// What to leave out, in `.gitignore` syntax, relative to `root`.
    pub exclude: Vec<String>,
    /// Whether to analyse the `tests` and `benches` folders of packages.
    pub tests: Option<bool>,
    /// Files of this size or larger are left out.
    pub max_file_bytes: Option<u64>,
    /// How an editor presents duplicates. Has no effect on the command line.
    pub severity: Option<Severity>,
    /// Folder of the `Cargo.toml` with these settings.
    #[serde(skip)]
    pub root: PathBuf,
}

impl Config {
    /// Settings from the nearest `Cargo.toml` in or above `path` that has any.
    ///
    /// # Errors
    /// If a `Cargo.toml` on the way cannot be read, or its settings are not valid.
    pub fn find(path: &Path) -> Result<Self, String> {
        let Ok(path) = path.canonicalize() else {
            return Ok(Self::default());
        };
        for folder in path.ancestors() {
            let manifest = folder.join("Cargo.toml");
            if !manifest.is_file() {
                continue;
            }
            let fail = |error: &dyn std::fmt::Display| format!("{}: {error}", manifest.display());
            let text = std::fs::read_to_string(&manifest).map_err(|e| fail(&e))?;
            if let Some(config) = Self::parse(&text).map_err(|e| fail(&e))? {
                return Ok(Self {
                    root: folder.to_owned(),
                    ..config
                });
            }
        }
        Ok(Self::default())
    }

    /// Settings of a package come before those of a workspace in the same file.
    fn parse(manifest: &str) -> Result<Option<Self>, toml::de::Error> {
        let manifest: toml::Table = manifest.parse()?;
        ["package", "workspace"]
            .iter()
            .find_map(|section| manifest.get(*section)?.get("metadata")?.get("dry"))
            .map(|settings| settings.clone().try_into())
            .transpose()
    }
}

#[cfg(test)]
mod tests {
    use super::Config;

    #[test]
    fn reads_package_and_workspace_settings() {
        let package = "[package.metadata.dry]\nmin-size = 60\nexclude = [\"gen/\"]\n";
        let workspace = "[workspace.metadata.dry]\ntests = true\nmax-file-bytes = 9\n";
        let config = Config::parse(package).unwrap().unwrap();
        assert_eq!(
            (config.min_size, config.exclude),
            (Some(60), vec!["gen/".to_owned()])
        );
        let config = Config::parse(workspace).unwrap().unwrap();
        assert_eq!((config.tests, config.max_file_bytes), (Some(true), Some(9)));
        let both = Config::parse(&format!("{workspace}{package}"))
            .unwrap()
            .unwrap();
        assert_eq!((both.min_size, both.tests), (Some(60), None));
        assert_eq!(Config::parse("[package]\nname = \"x\"\n").unwrap(), None);
    }

    #[test]
    fn a_misspelled_setting_is_an_error() {
        let error = Config::parse("[package.metadata.dry]\nmin-sise = 60\n").unwrap_err();
        assert!(error.to_string().contains("min-sise"), "{error}");
    }
}
