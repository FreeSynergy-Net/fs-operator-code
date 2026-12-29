//! The data of the security floor: the lowest good version of a crate of ours, one row per crate.
//!
//! Pattern: Value object with a strict reader – a closed schema (`changed_by`, `[[floor]]` rows with `crate`, `first_good`, `reason`,
//! `advisory`), one row per crate, only crates of ours (`fs-` prefix), one full release version (no range, no pre-release).

use semver::Version;
use toml::{Table, Value};

/// One row: the lowest version of a crate without the flaw.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FloorRow {
    /// The crate name (always one of ours).
    pub krate: String,
    /// The lowest good version.
    pub first_good: Version,
    /// What the flaw allowed, in plain words.
    pub reason: String,
    /// The name of the fix.
    pub advisory: String,
}

fn text<'a>(table: &'a Table, key: &str, what: &str) -> Result<&'a str, String> {
    match table.get(key) {
        Some(Value::String(s)) if !s.trim().is_empty() => Ok(s),
        Some(Value::String(_)) => Err(format!("{what}: the key `{key}` is empty")),
        Some(_) => Err(format!("{what}: the key `{key}` is not a text")),
        None => Err(format!("{what}: the key `{key}` is missing")),
    }
}

fn row(table: &Table, number: usize) -> Result<FloorRow, String> {
    let what = format!("floor row {number}");
    for key in table.keys() {
        if !["crate", "first_good", "reason", "advisory"].contains(&key.as_str()) {
            return Err(format!("{what}: unknown key `{key}`"));
        }
    }
    let krate = text(table, "crate", &what)?;
    if !krate.starts_with("fs-") {
        return Err(format!(
            "{what}: the crate `{krate}` is not one of ours (it must start with `fs-`)"
        ));
    }
    let raw = text(table, "first_good", &what)?;
    let first_good = Version::parse(raw).map_err(|why| {
        format!("{what}: `first_good` = \"{raw}\" is not one full semver version ({why})")
    })?;
    if !first_good.pre.is_empty() {
        return Err(format!(
            "{what}: `first_good` = \"{raw}\" is a pre-release; the floor must be a release version"
        ));
    }
    Ok(FloorRow {
        krate: krate.to_owned(),
        first_good,
        reason: text(table, "reason", &what)?.to_owned(),
        advisory: text(table, "advisory", &what)?.to_owned(),
    })
}

/// The rows of a floor file.
///
/// # Errors
/// A sentence naming the first problem: bad TOML, an unknown top-level key, a missing or unknown key, a duplicate crate, a crate that is not
/// ours, a range or pre-release as `first_good`.
pub fn parse_floor(source: &str) -> Result<Vec<FloorRow>, String> {
    let top: Table = source
        .parse()
        .map_err(|why| format!("the floor file is not valid TOML: {why}"))?;
    for key in top.keys() {
        if key != "changed_by" && key != "floor" {
            return Err(format!(
                "the floor file has an unknown top-level key `{key}`"
            ));
        }
    }
    text(&top, "changed_by", "the floor file")?;
    let list = match top.get("floor") {
        Some(Value::Array(list)) => list.as_slice(),
        Some(_) => {
            return Err("the key `floor` must be an array of tables (`[[floor]]`)".to_owned());
        }
        None => &[],
    };
    let mut rows: Vec<FloorRow> = Vec::new();
    for (index, value) in list.iter().enumerate() {
        let Value::Table(table) = value else {
            return Err(format!("floor row {}: not a table", index + 1));
        };
        let parsed = row(table, index + 1)?;
        // one row per crate in the one normal form cargo uses (`-` and `_` alike)
        if rows
            .iter()
            .any(|r| r.krate.replace('_', "-") == parsed.krate.replace('_', "-"))
        {
            return Err(format!(
                "the crate `{}` has more than one floor row (one row per crate)",
                parsed.krate
            ));
        }
        rows.push(parsed);
    }
    Ok(rows)
}
