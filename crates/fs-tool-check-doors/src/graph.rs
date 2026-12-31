//! The dependency graph and the workspace table as the plain data of the rule `test-only-feature`.
//!
//! Pattern: Adapter – `cargo metadata` and the root manifest in, a `FeatureGraph` out; the judgement is the rule's.

use std::path::Path;

use cargo_metadata::{DependencyKind as CargoKind, Metadata};
use fs_operator_code::{
    DependencyDeclaration, DependencyKind, FeatureGraph, PackageInfo, WorkspaceEntry,
};
use toml::{Table, Value};

fn kind(kind: CargoKind) -> DependencyKind {
    match kind {
        CargoKind::Development => DependencyKind::Development,
        CargoKind::Build => DependencyKind::Build,
        _ => DependencyKind::Normal,
    }
}

/// The packages of the graph with their declarations and features.
fn packages(meta: &Metadata) -> Vec<PackageInfo> {
    let root = meta.workspace_root.as_std_path();
    meta.packages
        .iter()
        .map(|package| PackageInfo {
            name: package.name.clone(),
            manifest: package
                .manifest_path
                .as_std_path()
                .strip_prefix(root)
                .map_or_else(
                    |_| "Cargo.toml".to_owned(),
                    |path| path.to_string_lossy().replace('\\', "/"),
                ),
            member: meta.workspace_members.contains(&package.id),
            dependencies: package
                .dependencies
                .iter()
                .map(|d| DependencyDeclaration {
                    name: d.name.clone(),
                    rename: d.rename.clone(),
                    kind: kind(d.kind),
                    target: d.target.as_ref().map(ToString::to_string),
                    features: d.features.clone(),
                    uses_default: d.uses_default_features,
                })
                .collect(),
            features: package.features.clone(),
        })
        .collect()
}

/// `[workspace.dependencies]` is not in `cargo metadata` (an unused entry is nowhere else), so the root manifest is read.
fn workspace(root: &Path) -> Result<Vec<WorkspaceEntry>, String> {
    let path = root.join("Cargo.toml");
    let unreadable = |what: &str| format!("{}: {what}", path.display());
    let text = std::fs::read_to_string(&path).map_err(|why| unreadable(&why.to_string()))?;
    let manifest: Table = toml::from_str(&text).map_err(|why| unreadable(&why.to_string()))?;
    let Some(entries) = manifest
        .get("workspace")
        .and_then(|w| w.get("dependencies"))
    else {
        return Ok(Vec::new());
    };
    let entries = entries
        .as_table()
        .ok_or_else(|| unreadable("workspace.dependencies is not a table"))?;
    let mut out = Vec::new();
    for (key, entry) in entries {
        let features = match entry.get("features") {
            None => Vec::new(),
            Some(list) => list
                .as_array()
                .and_then(|rows| {
                    rows.iter()
                        .map(|row| row.as_str().map(str::to_owned))
                        .collect::<Option<Vec<_>>>()
                })
                .ok_or_else(|| unreadable("features is not a list of names"))?,
        };
        let default_on = entry
            .get("default-features")
            .or_else(|| entry.get("default_features"))
            .and_then(Value::as_bool)
            != Some(false);
        out.push(WorkspaceEntry {
            key: key.clone(),
            package: entry
                .get("package")
                .and_then(Value::as_str)
                .unwrap_or(key)
                .to_owned(),
            features,
            default_on,
        });
    }
    Ok(out)
}

/// The graph of `meta` and the workspace table of the manifest at the workspace root.
///
/// # Errors
/// The root manifest cannot be read or has a shape that is not understood (never green).
pub fn feature_graph(meta: &Metadata) -> Result<FeatureGraph, String> {
    Ok(FeatureGraph {
        packages: packages(meta),
        workspace: workspace(meta.workspace_root.as_std_path())?,
    })
}
