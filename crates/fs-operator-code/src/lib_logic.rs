//! The rule `no-logic-in-lib`: `lib.rs` and `mod.rs` hold no function with a body (only modules and re-exports).
//!
//! Pattern: Check (pure rule over a source file); any other file has no opinion. A line counts when it starts (after spaces) with
//! `fn`, `pub fn`, `async fn` or `pub async fn`, a name, and has a `{` on the same line.

use fs_object_finding::{Finding, Level};

use crate::finding::at_line;
use crate::{SourceFile, check_rule};

/// The rule `no-logic-in-lib`.
#[derive(Clone, Copy, Debug, Default)]
pub struct NoLogicInLib;

/// Whether `line` declares a function with a body on this line.
fn declares_function(line: &str) -> bool {
    let rest = line.trim_start();
    let rest = rest.strip_prefix("pub ").map_or(rest, str::trim_start);
    let rest = rest.strip_prefix("async ").map_or(rest, str::trim_start);
    let Some(rest) = rest.strip_prefix("fn ") else {
        return false;
    };
    let rest = rest.trim_start();
    let name_len = rest
        .chars()
        .take_while(|c| c.is_alphanumeric() || *c == '_')
        .count();
    name_len > 0 && rest.contains('{')
}

fn apply(file: &SourceFile) -> Option<Vec<Finding>> {
    if !file.is_crate_source() || !matches!(file.name(), "lib.rs" | "mod.rs") {
        return None;
    }
    Some(
        file.text()
            .lines()
            .enumerate()
            .filter(|(_, line)| declares_function(line))
            .map(|(index, _)| {
                at_line(
                    file,
                    index + 1,
                    Level::Error,
                    "no-logic-in-lib",
                    "logic-in-lib",
                )
            })
            .collect(),
    )
}

check_rule!(NoLogicInLib, "no-logic-in-lib", apply);
