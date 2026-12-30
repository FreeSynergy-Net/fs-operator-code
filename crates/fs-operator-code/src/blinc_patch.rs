//! The rule `blinc-patch`: a migrated program takes Blinc only through `fs-components`. In its `Cargo.toml` no dependency names Blinc, a
//! dependency on `fs-components` is a git dependency on exactly the FreeSynergy repository (either organisation) with a `tag` or a commit
//! `rev` (never a branch), no `[patch]` or `[replace]` names Blinc or `fs-components`; in a cargo config (`.cargo/config.toml`, `.cargo/config`)
//! there is no such patch, no `paths` override and no `[source]` entry that names them. The host runs the rule only for a repository that is
//! switched to components-only and is not `fs-components` itself; any other file has no opinion.
//!
//! Pattern: Check (pure rule over a source file). Limits, as cards: the one-version rule across all manifests, the `include` chain of a cargo
//! config and the lock-with-Blinc bypass check need more than one file.

use fs_core_operators::{Check, Operator, Outcome};
use fs_object_finding::{Finding, Level};
use toml::{Table, Value};

use crate::SourceFile;
use crate::finding::at_line;

/// The rule `blinc-patch`.
#[derive(Clone, Copy, Debug, Default)]
pub struct BlincPatch;

const DEPENDENCY_TABLES: [&str; 3] = ["dependencies", "dev-dependencies", "build-dependencies"];

/// A repository address in one normal form: lower case, no trailing `/`, no `.git`.
fn normal(url: &str) -> String {
    let lower = url.to_lowercase();
    let lower = lower.trim_end_matches('/');
    lower.strip_suffix(".git").unwrap_or(lower).to_owned()
}

/// Any repository whose last part is `fs-components`.
fn names_components(url: &str) -> bool {
    normal(url).ends_with("/fs-components")
}

/// Exactly the FreeSynergy repository, either organisation, over https, ssh or the scp form.
fn is_components(url: &str) -> bool {
    let url = normal(url);
    ["https://", "https://www.", "ssh://git@", "git@"]
        .iter()
        .any(|scheme| {
            ["/", ":"].iter().any(|sep| {
                ["freesynergy", "freesynergy-net"]
                    .iter()
                    .any(|org| url == format!("{scheme}github.com{sep}{org}/fs-components"))
            })
        })
}

/// A tag, or a `rev` that is a commit hash (`rev = "main"` would hide a branch).
fn fixed_version(spec: &Table) -> bool {
    spec.contains_key("tag")
        || spec.get("rev").and_then(Value::as_str).is_some_and(|rev| {
            (7..=40).contains(&rev.len()) && rev.bytes().all(|b| b.is_ascii_hexdigit())
        })
}

fn forbidden_text(parts: &[String]) -> bool {
    let all = parts.join(" ").to_lowercase();
    all.contains("blinc") || all.contains("fs-components")
}

fn dependency_tables<'a>(doc: &'a Table, out: &mut Vec<&'a Table>) {
    for (key, value) in doc {
        match (key.as_str(), value) {
            (k, Value::Table(table)) if DEPENDENCY_TABLES.contains(&k) => out.push(table),
            ("target", Value::Table(targets)) => {
                for target in targets.values().filter_map(Value::as_table) {
                    dependency_tables(target, out);
                }
            }
            ("workspace", Value::Table(workspace)) => dependency_tables(workspace, out),
            _ => {}
        }
    }
}

fn dependency_keys(name: &str, spec: &Value) -> Vec<&'static str> {
    let table = spec.as_table();
    let text = |key: &str| {
        table
            .and_then(|t| t.get(key))
            .and_then(Value::as_str)
            .unwrap_or_default()
    };
    let (real, git) = (
        table.map_or(name, |_| {
            if text("package").is_empty() {
                name
            } else {
                text("package")
            }
        }),
        text("git"),
    );
    let mut keys = Vec::new();
    if format!("{name} {real} {git}")
        .to_lowercase()
        .contains("blinc")
    {
        keys.push("blinc-dependency");
    }
    if name == "fs-components" || real == "fs-components" {
        let inherited = table.is_some_and(|t| t.get("workspace") == Some(&Value::Boolean(true)));
        if !inherited && !table.is_some_and(|t| is_components(git) && fixed_version(t)) {
            keys.push("components-pin-bad");
        }
    } else if names_components(git) && !is_components(git) {
        keys.push("components-url-bad");
    } else if is_components(git) && !table.is_some_and(fixed_version) {
        keys.push("components-pin-bad");
    }
    keys
}

fn patch_keys(doc: &Table) -> Vec<&'static str> {
    let mut keys = Vec::new();
    if let Some(Value::Table(sources)) = doc.get("patch") {
        for (source, entries) in sources {
            for (name, spec) in entries.as_table().into_iter().flatten() {
                if forbidden_text(&[source.clone(), name.clone(), spec.to_string()]) {
                    keys.push("patch-forbidden");
                }
            }
        }
    }
    if let Some(Value::Table(entries)) = doc.get("replace") {
        keys.extend(
            entries
                .iter()
                .filter(|(name, spec)| forbidden_text(&[(*name).clone(), spec.to_string()]))
                .map(|_| "patch-forbidden"),
        );
    }
    keys
}

fn config_keys(doc: &Table) -> Vec<&'static str> {
    let mut keys = patch_keys(doc);
    if doc
        .get("paths")
        .is_some_and(|paths| paths.as_array().is_none_or(|list| !list.is_empty()))
    {
        keys.push("paths-override");
    }
    if let Some(Value::Table(sources)) = doc.get("source") {
        keys.extend(
            sources
                .iter()
                .filter(|(name, spec)| forbidden_text(&[(*name).clone(), spec.to_string()]))
                .map(|_| "source-forbidden"),
        );
    }
    keys
}

fn is_config(path: &str) -> bool {
    path.ends_with(".cargo/config.toml") || path.ends_with(".cargo/config")
}

impl Operator for BlincPatch {
    type Input = SourceFile;
    type Yes = Vec<Finding>;

    fn name(&self) -> &'static str {
        "blinc-patch"
    }

    fn version(&self) -> u32 {
        1
    }

    fn decide(&self, input: &SourceFile) -> Outcome<Self::Yes> {
        if !input.has_valid_path() {
            return Outcome::no(self.name(), "path-bad");
        }
        let manifest = input.name() == "Cargo.toml";
        if !manifest && !is_config(input.path()) {
            return Outcome::Nothing;
        }
        let at = |key: &str| at_line(input, 1, Level::Error, "blinc-patch", key);
        let Ok(doc) = input.text().parse::<Table>() else {
            return Outcome::Yes(vec![at("not-toml")]);
        };
        let mut keys = if manifest {
            let mut tables = Vec::new();
            dependency_tables(&doc, &mut tables);
            let mut keys: Vec<&str> = tables
                .iter()
                .flat_map(|table| table.iter())
                .flat_map(|(name, spec)| dependency_keys(name, spec))
                .collect();
            keys.extend(patch_keys(&doc));
            keys
        } else {
            config_keys(&doc)
        };
        keys.sort_unstable();
        Outcome::Yes(keys.into_iter().map(at).collect())
    }
}

impl Check<Finding> for BlincPatch {}
