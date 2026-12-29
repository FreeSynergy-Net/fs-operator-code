//! The rule `file-length`: a Rust source file of more than 300 lines is an error, of more than 200 lines a warning.
//!
//! Pattern: Check (pure rule over a source file); generated files and files that are not Rust have no opinion.

use fs_object_finding::{Finding, Level};

use crate::finding::at_line;
use crate::{SourceFile, check_rule};

/// The most lines a file may have; one more is an error.
pub const FILE_HARD_LIMIT: usize = 300;
/// The lines above which a file is a warning.
pub const FILE_SOFT_LIMIT: usize = 200;

/// The rule `file-length`.
#[derive(Clone, Copy, Debug, Default)]
pub struct FileLength;

fn apply(file: &SourceFile) -> Option<Vec<Finding>> {
    if !file.is_rust() || file.is_generated() {
        return None;
    }
    let lines = file.text().lines().count();
    let found = if lines > FILE_HARD_LIMIT {
        Some((FILE_HARD_LIMIT + 1, Level::Error, "file-too-long"))
    } else if lines > FILE_SOFT_LIMIT {
        Some((FILE_SOFT_LIMIT + 1, Level::Warning, "file-long"))
    } else {
        None
    };
    Some(
        found
            .map(|(line, level, text)| at_line(file, line, level, "file-length", text))
            .into_iter()
            .collect(),
    )
}

check_rule!(FileLength, "file-length", apply);
