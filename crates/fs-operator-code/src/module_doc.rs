//! The rule `module-doc`: every Rust file below `src/` starts with a `//!` module doc on line 1.
//!
//! Pattern: Check (pure rule over a source file); a file that is not crate source has no opinion.

use fs_object_finding::{Finding, Level};

use crate::finding::at_line;
use crate::{SourceFile, check_rule};

/// The rule `module-doc`.
#[derive(Clone, Copy, Debug, Default)]
pub struct ModuleDoc;

fn apply(file: &SourceFile) -> Option<Vec<Finding>> {
    if !file.is_crate_source() {
        return None;
    }
    let documented = file
        .text()
        .lines()
        .next()
        .is_some_and(|line| line.starts_with("//!"));
    Some(if documented {
        Vec::new()
    } else {
        vec![at_line(
            file,
            1,
            Level::Error,
            "module-doc",
            "module-doc-missing",
        )]
    })
}

check_rule!(ModuleDoc, "module-doc", apply);
