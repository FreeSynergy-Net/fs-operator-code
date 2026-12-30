//! The rule `lock-sources`: every shared library of a list appears in exactly ONE version and ONE source in a `Cargo.lock` (two versions, or the
//! same version from two git addresses, tags or commits, are two copies of the same library in one program). The list is DATA handed to the
//! rule. Every file named `Cargo.lock` is read; any other file has no opinion. The `only_from` switch of the old gate (a library from one
//! repository only) is a card.
//!
//! Pattern: Check (pure rule over a source file) with its data (the library names) as a constructor argument.

use std::collections::{BTreeMap, BTreeSet};

use fs_core_operators::{Check, Operator, Outcome};
use fs_object_finding::{Finding, Level};
use toml::{Table, Value};

use crate::SourceFile;
use crate::finding::at_line;

/// The rule `lock-sources`, over the library names it was given.
#[derive(Clone, Debug)]
pub struct LockSources {
    libraries: BTreeSet<String>,
}

impl LockSources {
    /// The rule over `libraries` (a name is compared as written in the lock: `-` and `_` are different names to the lock file of cargo).
    #[must_use]
    pub fn new<'a>(libraries: impl IntoIterator<Item = &'a str>) -> Self {
        Self {
            libraries: libraries.into_iter().map(str::to_owned).collect(),
        }
    }

    /// How many libraries the list has (an empty list finds nothing: a gate must not take one).
    #[must_use]
    pub fn len(&self) -> usize {
        self.libraries.len()
    }

    /// True when the list has no library.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.libraries.is_empty()
    }
}

impl Operator for LockSources {
    type Input = SourceFile;
    type Yes = Vec<Finding>;

    fn name(&self) -> &'static str {
        "lock-sources"
    }

    fn version(&self) -> u32 {
        1
    }

    fn decide(&self, input: &SourceFile) -> Outcome<Self::Yes> {
        if !input.has_valid_path() {
            return Outcome::no(self.name(), "path-bad");
        }
        if input.name() != "Cargo.lock" || self.libraries.is_empty() {
            return Outcome::Nothing;
        }
        let found = |key: &str| at_line(input, 1, Level::Error, "lock-sources", key);
        let Ok(table) = input.text().parse::<Table>() else {
            return Outcome::Yes(vec![found("lock-not-toml")]);
        };
        let mut seen: BTreeMap<&str, BTreeSet<(String, String)>> = BTreeMap::new();
        for package in table
            .get("package")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(Value::as_table)
        {
            let text = |key: &str| package.get(key).and_then(Value::as_str).unwrap_or_default();
            if let Some(name) = self.libraries.get(text("name")) {
                seen.entry(name.as_str())
                    .or_default()
                    .insert((text("version").to_owned(), text("source").to_owned()));
            }
        }
        Outcome::Yes(
            seen.values()
                .filter(|copies| copies.len() > 1)
                .map(|_| found("library-twice"))
                .collect(),
        )
    }
}

impl Check<Finding> for LockSources {}
