//! `FeatureGraph`: the input of the rule `test-only-feature`: the packages of a dependency graph with their dependency declarations and their
//! features, and the `[workspace.dependencies]` entries of the root manifest.
//!
//! Pattern: Value object – plain data; the host runs `cargo metadata` and reads the root manifest and hands over what they say, a rule never
//! starts a process and never reads a manifest.

use std::collections::BTreeMap;

/// The table a dependency is declared in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DependencyKind {
    /// `[dependencies]`.
    Normal,
    /// `[build-dependencies]`.
    Build,
    /// `[dev-dependencies]`.
    Development,
}

/// One dependency declaration of a package.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DependencyDeclaration {
    /// The name of the package it depends on.
    pub name: String,
    /// The name it has in the manifest, when renamed.
    pub rename: Option<String>,
    /// The table.
    pub kind: DependencyKind,
    /// The `target.'...'` condition, when the declaration has one.
    pub target: Option<String>,
    /// The features the declaration asks for.
    pub features: Vec<String>,
    /// The declaration leaves `default-features` on.
    pub uses_default: bool,
}

/// One package of the graph.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PackageInfo {
    /// The name.
    pub name: String,
    /// The manifest, relative to the workspace root, with `/`.
    pub manifest: String,
    /// The package is a member of the workspace under check (only members are judged; every package forwards).
    pub member: bool,
    /// The dependency declarations.
    pub dependencies: Vec<DependencyDeclaration>,
    /// The features: name -> the entries it switches on (`f`, `dep:d`, `d/f`, `d?/f`).
    pub features: BTreeMap<String, Vec<String>>,
}

/// One entry of `[workspace.dependencies]`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WorkspaceEntry {
    /// The key.
    pub key: String,
    /// The package it names (`package = ...`, else the key).
    pub package: String,
    /// The features it asks for.
    pub features: Vec<String>,
    /// `default-features` is not false.
    pub default_on: bool,
}

/// The graph and the workspace table.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FeatureGraph {
    /// Every package of the graph.
    pub packages: Vec<PackageInfo>,
    /// The entries of `[workspace.dependencies]` of the root manifest.
    pub workspace: Vec<WorkspaceEntry>,
}
