//! The rule `security-floor`: no repo depends on a version of one of our crates below its security floor. A `Cargo.lock` is read for every
//! `[[package]]` (so an older line counts too), a `Cargo.toml` for the LOWEST version each requirement admits (raising only the lock would not
//! stop the next fresh resolve). A path or git dependency without a version is judged by nothing here; every other file has no opinion.
//!
//! Pattern: Check (pure rule over a source file) with its data (the floor rows) as a constructor argument. Limit, stated: `>x.y.z` is judged by
//! `x.y.z` itself, so it can only give a false red, never a false green.

use fs_core_operators::{Check, Operator, Outcome};
use fs_object_finding::{Finding, Level};
use semver::{Comparator, Op, Version, VersionReq};
use toml::{Table, Value};

use crate::SourceFile;
use crate::finding::at_line;
use crate::floor_data::FloorRow;

/// The rule `security-floor`, over the rows it was given.
#[derive(Clone, Debug)]
pub struct SecurityFloor {
    rows: Vec<FloorRow>,
}

impl SecurityFloor {
    /// The rule over `rows`, which come from [`crate::parse_floor`] (there is no default: a rule with no data is no rule, and an empty floor is clean only as the parse of the real file).
    #[must_use]
    pub const fn new(rows: Vec<FloorRow>) -> Self {
        Self { rows }
    }
}

/// A crate name in one normal form: cargo treats `-` and `_` alike.
fn normal(name: &str) -> String {
    name.replace('_', "-")
}

/// The lowest version a requirement admits: the highest of the lower bounds of its comparators (`<` and `<=` give none, so 0.0.0).
fn lowest(req: &VersionReq) -> Version {
    req.comparators
        .iter()
        .map(lower_bound)
        .max()
        .unwrap_or_else(|| Version::new(0, 0, 0))
}

fn lower_bound(c: &Comparator) -> Version {
    match c.op {
        Op::Less | Op::LessEq => Version::new(0, 0, 0),
        Op::Wildcard if c.minor.is_none() => Version::new(c.major, 0, 0),
        _ => Version {
            major: c.major,
            minor: c.minor.unwrap_or(0),
            patch: c.patch.unwrap_or(0),
            pre: c.pre.clone(),
            build: semver::BuildMetadata::EMPTY,
        },
    }
}

/// How many entries of a lock or a manifest are below the floor (each is one finding), or `None` when the file cannot be read.
fn below_floor(file: &SourceFile, rows: &[FloorRow]) -> Option<usize> {
    let table: Table = file.text().parse().ok()?;
    if file.name() == "Cargo.lock" {
        lock_count(&table, rows)
    } else {
        manifest_count(&table, rows)
    }
}

fn lock_count(table: &Table, rows: &[FloorRow]) -> Option<usize> {
    let Some(Value::Array(packages)) = table.get("package") else {
        return Some(0);
    };
    let mut count = 0;
    for package in packages.iter().filter_map(Value::as_table) {
        let (Some(name), Some(version)) = (
            package.get("name").and_then(Value::as_str),
            package.get("version").and_then(Value::as_str),
        ) else {
            continue;
        };
        for row in rows.iter().filter(|r| normal(&r.krate) == normal(name)) {
            if Version::parse(version).ok()? < row.first_good {
                count += 1;
            }
        }
    }
    Some(count)
}

const KINDS: [&str; 3] = ["dependencies", "dev-dependencies", "build-dependencies"];

fn kinds_of<'a>(parent: &'a Table, found: &mut Vec<&'a Table>) {
    for kind in KINDS {
        if let Some(Value::Table(t)) = parent.get(kind) {
            found.push(t);
        }
    }
}

fn dependency_tables(manifest: &Table) -> Vec<&Table> {
    let mut found = Vec::new();
    kinds_of(manifest, &mut found);
    if let Some(Value::Table(t)) = manifest
        .get("workspace")
        .and_then(Value::as_table)
        .and_then(|ws| ws.get("dependencies"))
    {
        found.push(t);
    }
    if let Some(Value::Table(targets)) = manifest.get("target") {
        for target in targets.values().filter_map(Value::as_table) {
            kinds_of(target, &mut found);
        }
    }
    found
}

fn manifest_count(table: &Table, rows: &[FloorRow]) -> Option<usize> {
    let mut count = 0;
    for deps in dependency_tables(table) {
        for (key, spec) in deps {
            let (name, requirement) = match spec {
                Value::String(req) => (key.as_str(), Some(req.as_str())),
                Value::Table(t) => (
                    t.get("package").and_then(Value::as_str).unwrap_or(key),
                    t.get("version").and_then(Value::as_str),
                ),
                _ => continue,
            };
            let Some(requirement) = requirement else {
                continue;
            };
            for row in rows.iter().filter(|r| normal(&r.krate) == normal(name)) {
                if lowest(&VersionReq::parse(requirement).ok()?) < row.first_good {
                    count += 1;
                }
            }
        }
    }
    Some(count)
}

impl Operator for SecurityFloor {
    type Input = SourceFile;
    type Yes = Vec<Finding>;

    fn name(&self) -> &'static str {
        "security-floor"
    }

    fn version(&self) -> u32 {
        1
    }

    fn decide(&self, input: &SourceFile) -> Outcome<Self::Yes> {
        if !input.has_valid_path() {
            return Outcome::no(self.name(), "path-bad");
        }
        if !matches!(input.name(), "Cargo.lock" | "Cargo.toml") {
            return Outcome::Nothing;
        }
        match below_floor(input, &self.rows) {
            Some(count) => Outcome::Yes(
                (0..count)
                    .map(|_| at_line(input, 1, Level::Error, "security-floor", "below-floor"))
                    .collect(),
            ),
            None => Outcome::no(self.name(), "unreadable"),
        }
    }
}

impl Check<Finding> for SecurityFloor {}
