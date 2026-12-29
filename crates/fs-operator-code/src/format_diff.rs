//! The check `format-diff`: the output of `cargo fmt --check` (`Diff in <file>:<line>:` blocks) as findings, one per block.
//!
//! Pattern: Check (pure parser over the report of a tool run); a block names the first line that differs from the formatted text.

use fs_object_finding::{Finding, Level, Place, Position, Rule};

use crate::CommandReport;

/// The check `format-diff`.
#[derive(Clone, Copy, Debug, Default)]
pub struct FormatDiff;

/// One `Diff in <path>:<line>:` header: the raw path and the line.
fn header(line: &str) -> Option<(&str, u32)> {
    let rest = line
        .strip_prefix("Diff in ")?
        .trim_end()
        .trim_end_matches(':');
    let (path, number) = rest.rsplit_once(':')?;
    Some((path, number.parse().ok()?))
}

fn apply(report: &CommandReport) -> Option<Vec<Finding>> {
    let mut found = Vec::new();
    for (raw, line) in report.stdout().lines().filter_map(header) {
        let path = report.inside(raw)?;
        let start = Position::new(line.max(1), 1).ok()?;
        found.push(Finding {
            place: Place::new(&path, start, None).ok()?,
            level: Level::Error,
            rule: Rule::parse("format-diff").ok()?,
            text: "format-differs".to_owned(),
            fix: Some("format-run".to_owned()),
        });
    }
    Some(found)
}

command_check!(FormatDiff, "format-diff", apply);
