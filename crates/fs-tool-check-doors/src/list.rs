//! The central list as this host needs it: which paths are guarded and which crates they belong to.
//!
//! Pattern: Value object – the guarded paths of the central `clippy.toml`; the canary is the path that never resolves.

use std::collections::BTreeSet;
use std::path::Path;

use toml::Value;

/// The path that never resolves: its warning proves that a crate was checked with the central list.
pub const CANARY: &str = "core::fs_doors_canary";

/// The guarded paths of the central `clippy.toml`.
#[derive(Debug)]
pub struct CentralList {
    /// Methods and fields, without the canary.
    pub paths: BTreeSet<String>,
}

fn paths_of(table: &toml::Table, key: &str) -> Result<Vec<String>, String> {
    match table.get(key) {
        None => Ok(Vec::new()),
        Some(Value::Array(rows)) => rows
            .iter()
            .map(|row| {
                row.get("path")
                    .and_then(Value::as_str)
                    .map(str::to_owned)
                    .ok_or_else(|| format!("a row of `{key}` has no path"))
            })
            .collect(),
        Some(_) => Err(format!("`{key}` is no list")),
    }
}

impl CentralList {
    /// Reads the list.
    ///
    /// # Errors
    /// Unreadable, empty or without the canary.
    pub fn read(file: &Path) -> Result<Self, String> {
        let text =
            std::fs::read_to_string(file).map_err(|why| format!("{}: {why}", file.display()))?;
        let table: toml::Table =
            toml::from_str(&text).map_err(|why| format!("{}: {why}", file.display()))?;
        let mut paths: BTreeSet<String> = paths_of(&table, "disallowed-methods")?
            .into_iter()
            .chain(paths_of(&table, "disallowed-fields")?)
            .collect();
        if !paths.remove(CANARY) || paths.is_empty() {
            return Err(format!(
                "{}: the canary {CANARY} or the entries are missing",
                file.display()
            ));
        }
        Ok(Self { paths })
    }

    /// The package names the list guards (`fs_settings::..` -> `fs-settings`).
    #[must_use]
    pub fn crates(&self) -> BTreeSet<String> {
        self.paths
            .iter()
            .filter_map(|path| path.split("::").next())
            .map(|name| name.replace('_', "-"))
            .collect()
    }
}
