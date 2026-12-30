//! `DoorExceptions`: the exception list of the rule `door-use`: the only place that lets a use of a guarded path through.
//!
//! Pattern: Value object read from data – the list is a TOML text handed in (`[[holder]]`, `[[allow]]`, `[[open]]`, `[[not-yet]]`), checked
//! on reading: an unknown key, an entry without a reason and an `[[open]]` without `removed-by` make the whole list unreadable.

use semver::Version;
use toml::{Table, Value};

/// A package that holds a connection: any number of uses of its paths is its job.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Holder {
    /// The repository.
    pub repo: String,
    /// The package.
    pub package: String,
    /// The paths.
    pub paths: Vec<String>,
}

/// A counted exception: so many uses of one path in one file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Counted {
    /// The repository.
    pub repo: String,
    /// The file, relative to the workspace root.
    pub file: String,
    /// The path.
    pub path: String,
    /// How many uses.
    pub count: usize,
    /// Set only for an `[[open]]` entry: the work that removes the use.
    pub removed_by: String,
}

/// A listed path that older versions of its crate do not have.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NotYet {
    /// The path.
    pub path: String,
    /// Tolerated only while the resolved version of the crate is lower than this.
    pub below: Version,
}

/// The whole list.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DoorExceptions {
    /// The connection holders.
    pub holders: Vec<Holder>,
    /// The lasting exceptions.
    pub allowed: Vec<Counted>,
    /// The known open sites.
    pub open: Vec<Counted>,
    /// The paths that are not in older versions.
    pub not_yet: Vec<NotYet>,
}

fn text(entry: &Table, key: &str) -> Result<String, String> {
    match entry.get(key) {
        Some(Value::String(value)) if !value.trim().is_empty() => Ok(value.clone()),
        _ => Err(format!("`{key}` is missing or empty")),
    }
}

fn only(entry: &Table, keys: &[&str]) -> Result<(), String> {
    match entry.keys().find(|key| !keys.contains(&key.as_str())) {
        Some(key) => Err(format!("unknown key `{key}`")),
        None => Ok(()),
    }
}

fn entries<'a>(list: &'a Table, name: &str) -> Result<Vec<&'a Table>, String> {
    match list.get(name) {
        None => Ok(Vec::new()),
        Some(Value::Array(rows)) => rows
            .iter()
            .map(|row| {
                row.as_table()
                    .ok_or_else(|| format!("[[{name}]] row is no table"))
            })
            .collect(),
        Some(_) => Err(format!("`{name}` is no list of tables")),
    }
}

fn counted(entry: &Table, open: bool) -> Result<Counted, String> {
    only(
        entry,
        &["repo", "file", "path", "count", "reason", "removed-by"],
    )?;
    text(entry, "reason")?;
    let count = entry
        .get("count")
        .and_then(Value::as_integer)
        .and_then(|count| usize::try_from(count).ok())
        .ok_or("`count` is missing or not a number")?;
    let removed_by = if open {
        text(entry, "removed-by")?
    } else {
        String::new()
    };
    Ok(Counted {
        repo: text(entry, "repo")?,
        file: text(entry, "file")?,
        path: text(entry, "path")?,
        count,
        removed_by,
    })
}

impl DoorExceptions {
    /// Reads the list.
    ///
    /// # Errors
    /// The text is no TOML, a key is unknown, an entry has no reason, a number or a version is wrong, an `[[open]]` has no `removed-by`.
    pub fn parse(source: &str) -> Result<Self, String> {
        let list: Table = toml::from_str(source).map_err(|why| why.to_string())?;
        only(&list, &["holder", "allow", "open", "not-yet"])?;
        let mut out = Self::default();
        for entry in entries(&list, "holder")? {
            only(entry, &["repo", "package", "paths", "reason"])?;
            text(entry, "reason")?;
            let paths = entry
                .get("paths")
                .and_then(Value::as_array)
                .and_then(|paths| {
                    paths
                        .iter()
                        .map(|p| p.as_str().map(str::to_owned))
                        .collect()
                })
                .ok_or("`paths` is missing or no list of text")?;
            out.holders.push(Holder {
                repo: text(entry, "repo")?,
                package: text(entry, "package")?,
                paths,
            });
        }
        for entry in entries(&list, "allow")? {
            out.allowed.push(counted(entry, false)?);
        }
        for entry in entries(&list, "open")? {
            out.open.push(counted(entry, true)?);
        }
        for entry in entries(&list, "not-yet")? {
            only(entry, &["path", "below", "until"])?;
            text(entry, "until")?;
            let below = text(entry, "below")?
                .parse()
                .map_err(|_| "`below` is no version".to_owned())?;
            out.not_yet.push(NotYet {
                path: text(entry, "path")?,
                below,
            });
        }
        Ok(out)
    }
}
