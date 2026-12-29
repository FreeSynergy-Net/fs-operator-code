//! The rule `pattern-line`: the module doc of every Rust file below `src/` names its pattern (a `Pattern:` line among the first 30 lines
//! that start with `//!`), except `lib.rs`, `mod.rs` and `main.rs`, which only declare and re-export.
//!
//! Pattern: Check (pure rule over a source file); a file that is not crate source, and a root module, have no opinion. The exemption of a
//! frozen folder (a lock file with the folder hash) is not read here: a card.

use fs_object_finding::{Finding, Level};

use crate::finding::at_line;
use crate::{SourceFile, check_rule};

/// How many lines at the top are read for the module doc.
const HEAD_LINES: usize = 30;

/// The rule `pattern-line`.
#[derive(Clone, Copy, Debug, Default)]
pub struct PatternLine;

fn apply(file: &SourceFile) -> Option<Vec<Finding>> {
    if !file.is_crate_source() || file.is_root_module() {
        return None;
    }
    let first = file.text().lines().next();
    // a file without a module doc is the finding of `module-doc`, not of this rule
    if !first.is_some_and(|line| line.starts_with("//!")) {
        return Some(Vec::new());
    }
    let named = file
        .text()
        .lines()
        .take(HEAD_LINES)
        .filter(|line| line.starts_with("//!"))
        .any(|line| line.contains("Pattern:"));
    Some(if named {
        Vec::new()
    } else {
        vec![at_line(
            file,
            1,
            Level::Error,
            "pattern-line",
            "pattern-line-missing",
        )]
    })
}

check_rule!(PatternLine, "pattern-line", apply);
