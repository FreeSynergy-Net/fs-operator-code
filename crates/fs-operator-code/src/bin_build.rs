//! The check `bin-build`: the output of `cargo build -p <crate> --bins --message-format=short` of a binary crate with default features only,
//! as findings, one per compiler error (`<path>:<line>:<col>: error[E0432]: ...`).
//!
//! Pattern: Check (pure parser over the report of a tool run); the text of a finding is the error code (`E0432`, or `compiler` for an error
//! with no code), a stable key, never the sentence of the compiler. A failed build whose output names no place (a missing dependency, a
//! lock that must change) is placed at the first line of `Cargo.toml` of the checkout, which is the manifest of the run and not a made-up file.
//! Which crates are built, with which flags and on which platform row is the business of the host, which runs the command and hands over the text.

use fs_object_finding::{Finding, Level, Place, Position, Rule};

use crate::CommandReport;

/// The check `bin-build`.
#[derive(Clone, Copy, Debug, Default)]
pub struct BinBuild;

/// One error line of the short format: the raw path, the line, the column and the error code.
fn error_place(line: &str) -> Option<(&str, u32, u32, &str)> {
    let (head, message) = line.split_once(": error")?;
    let (head, column) = head.rsplit_once(':')?;
    let (path, number) = head.rsplit_once(':')?;
    let code = message
        .strip_prefix('[')
        .and_then(|rest| rest.split_once(']'))
        .map_or("compiler", |(code, _)| code);
    Some((path, number.parse().ok()?, column.parse().ok()?, code))
}

fn finding(path: &str, line: u32, column: u32, code: &str) -> Option<Finding> {
    Some(Finding {
        place: Place::new(path, Position::new(line.max(1), column.max(1)).ok()?, None).ok()?,
        level: Level::Error,
        rule: Rule::parse("bin-build-error").ok()?,
        text: code.to_owned(),
        fix: None,
    })
}

fn apply(report: &CommandReport) -> Option<Vec<Finding>> {
    let text = format!("{}\n{}", report.stdout(), report.stderr());
    let mut found = Vec::new();
    for (raw, line, column, code) in text.lines().filter_map(error_place) {
        found.push(finding(&report.inside(raw)?, line, column, code)?);
    }
    if found.is_empty() && text.lines().any(|line| line.starts_with("error")) {
        found.push(finding("Cargo.toml", 1, 1, "compiler")?);
    }
    Some(found)
}

command_check!(BinBuild, "bin-build", apply);
