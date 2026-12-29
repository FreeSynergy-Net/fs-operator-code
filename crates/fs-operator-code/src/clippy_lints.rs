//! The check `clippy-lints`: the output of `cargo clippy --message-format=json` (one JSON object per line) as findings, one per lint
//! message with a place in the checkout.
//!
//! Pattern: Check (pure parser over the report of a tool run); the text of a finding is the lint code (`clippy::needless_return`), a stable
//! key, never the sentence of the compiler. Messages without a primary place (a summary) and notes are not findings.

use fs_object_finding::{Finding, Level, Place, Position, Rule};
use serde_json::Value;

use crate::CommandReport;

/// The check `clippy-lints`.
#[derive(Clone, Copy, Debug, Default)]
pub struct ClippyLints;

fn level_of(word: &str) -> Option<Level> {
    match word {
        "error" | "error: internal compiler error" => Some(Level::Error),
        "warning" => Some(Level::Warning),
        _ => None,
    }
}

/// The finding of one `compiler-message` line; `Ok(None)` for a line that is no finding, `Err(())` for a path outside the checkout.
fn finding_of(report: &CommandReport, line: &str) -> Result<Option<Finding>, ()> {
    let Ok(object) = serde_json::from_str::<Value>(line) else {
        return Ok(None);
    };
    if object.get("reason").and_then(Value::as_str) != Some("compiler-message") {
        return Ok(None);
    }
    let message = &object["message"];
    let Some(level) = message["level"].as_str().and_then(level_of) else {
        return Ok(None);
    };
    let Some(span) = message["spans"]
        .as_array()
        .and_then(|spans| spans.iter().find(|s| s["is_primary"] == Value::Bool(true)))
    else {
        return Ok(None);
    };
    let raw = span["file_name"].as_str().ok_or(())?;
    let path = report.inside(raw).ok_or(())?;
    let number = |key: &str| u32::try_from(span[key].as_u64().unwrap_or(1)).unwrap_or(u32::MAX);
    let start = Position::new(number("line_start").max(1), number("column_start").max(1))
        .map_err(|_| ())?;
    let code = message["code"]["code"].as_str().unwrap_or("compiler");
    Ok(Some(Finding {
        place: Place::new(&path, start, None).map_err(|_| ())?,
        level,
        rule: Rule::parse("clippy-lint").map_err(|_| ())?,
        text: code.to_owned(),
        fix: None,
    }))
}

fn apply(report: &CommandReport) -> Option<Vec<Finding>> {
    let mut found = Vec::new();
    for line in report.stdout().lines() {
        if let Some(finding) = finding_of(report, line).ok()? {
            found.push(finding);
        }
    }
    Some(found)
}

command_check!(ClippyLints, "clippy-lints", apply);
