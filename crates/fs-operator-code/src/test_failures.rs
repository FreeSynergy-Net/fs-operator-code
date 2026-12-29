//! The check `test-failures`: the output of `cargo test` or `cargo nextest run` as findings, one per panic (`panicked at <file>:<line>:<col>`).
//!
//! Pattern: Check (pure parser over the report of a tool run); a failed test with no panic place (a failed assertion in a harness, a
//! timeout) is placed at the first line of `Cargo.toml` of the checkout, which is the manifest of the run and not a made-up file.

use fs_object_finding::{Finding, Level, Place, Position, Rule};

use crate::CommandReport;

/// The check `test-failures`.
#[derive(Clone, Copy, Debug, Default)]
pub struct TestFailures;

/// The panic place of a line: the raw path, the line.
fn panic_place(line: &str) -> Option<(&str, u32)> {
    let (_, rest) = line.split_once(" panicked at ")?;
    let rest = rest.trim_end().trim_end_matches(':');
    let (rest, _column) = rest.rsplit_once(':')?;
    let (path, number) = rest.rsplit_once(':')?;
    Some((path, number.parse().ok()?))
}

/// A line that says a test failed (libtest `... FAILED`, nextest `FAIL [ ... ]`).
fn is_failed_test(line: &str) -> bool {
    let line = line.trim_start();
    (line.starts_with("test ") && line.ends_with("... FAILED")) || line.starts_with("FAIL [")
}

fn finding(path: &str, line: u32) -> Option<Finding> {
    Some(Finding {
        place: Place::new(path, Position::new(line.max(1), 1).ok()?, None).ok()?,
        level: Level::Error,
        rule: Rule::parse("test-failure").ok()?,
        text: "test-failed".to_owned(),
        fix: None,
    })
}

fn apply(report: &CommandReport) -> Option<Vec<Finding>> {
    let text = format!("{}\n{}", report.stdout(), report.stderr());
    let mut found = Vec::new();
    for (raw, line) in text.lines().filter_map(panic_place) {
        found.push(finding(&report.inside(raw)?, line)?);
    }
    if found.is_empty() && text.lines().any(is_failed_test) {
        found.push(finding("Cargo.toml", 1)?);
    }
    Some(found)
}

command_check!(TestFailures, "test-failures", apply);
