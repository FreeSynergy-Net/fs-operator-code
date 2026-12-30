//! `DoorEvidence`: the input of the rule `door-use`: what one build run said about the guarded doors (the paths of the central list).
//!
//! Pattern: Value object – plain data; the host runs the lint run with the central list (each use of a guarded path is a lint message) and
//! the metadata of the dependency graph, and hands over what it found, a rule never starts a process.

use std::collections::BTreeMap;

use semver::Version;

/// One use of a guarded path: the place, the path and the package it was found in.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct DoorUse {
    /// The file, relative to the workspace root, with `/`.
    pub file: String,
    /// The line, from 1.
    pub line: u32,
    /// The column, from 1.
    pub column: u32,
    /// The guarded path as written in the list (`crate::module::Type::function`).
    pub path: String,
    /// The package the use was found in.
    pub package: String,
}

/// Everything one run said about the central list.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DoorEvidence {
    /// The uses found.
    pub uses: Vec<DoorUse>,
    /// The highest resolved version of every package of the graph (by package name).
    pub versions: BTreeMap<String, Version>,
    /// Listed paths that do not resolve in the code.
    pub unresolved: Vec<String>,
    /// Checked packages that did not report the canary (the list did not reach them: nothing is proven for them).
    pub silent: Vec<String>,
}
