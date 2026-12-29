//! The rule `no-logic-in-lib`: `lib.rs` and `mod.rs` hold no function with a body (only modules and re-exports).
//!
//! Pattern: Check (pure rule over a source file); any other file has no opinion. A line counts when it starts (after spaces) with
//! an optional visibility (`pub`, `pub(crate)`, `pub(super)`), the qualifiers `const`, `async`, `unsafe`, `extern "C"` in any order, `fn`, a name,
//! and has a `{` on the same line.

use fs_object_finding::{Finding, Level};

use crate::SourceFile;
use crate::finding::at_line;

/// The rule `no-logic-in-lib`.
#[derive(Clone, Copy, Debug, Default)]
pub struct NoLogicInLib;

/// Whether `line` declares a function with a body on this line: an optional visibility (`pub`, `pub(crate)`, `pub(super)`, `pub(in ...)`),
/// any of the qualifiers `const`, `async`, `unsafe`, `extern` (with an optional ABI text), then `fn`, a name and a `{` on the same line.
fn declares_function(line: &str) -> bool {
    let mut rest = line.trim_start();
    if let Some(after) = rest.strip_prefix("pub") {
        if let Some(inner) = after.strip_prefix('(') {
            let Some((_, tail)) = inner.split_once(')') else {
                return false;
            };
            rest = tail.trim_start();
        } else if after.starts_with(char::is_whitespace) {
            rest = after.trim_start();
        }
    }
    loop {
        let before = rest;
        for qualifier in ["const ", "async ", "unsafe ", "extern "] {
            if let Some(after) = rest.strip_prefix(qualifier) {
                rest = after.trim_start();
                if qualifier == "extern " && rest.starts_with('"') {
                    rest = rest[1..]
                        .split_once('"')
                        .map_or("", |(_, tail)| tail)
                        .trim_start();
                }
            }
        }
        if rest == before {
            break;
        }
    }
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
