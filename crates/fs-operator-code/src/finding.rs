//! The one way a rule makes a finding: the place, the level, the rule name and the message key.
//!
//! Pattern: Factory function – a rule names its parts, this builds the value; the names it passes are constants of the rule, so a failure
//! here is a bug of the rule and shows in its test.

use fs_object_finding::{Finding, Level, Place, Position, Rule};

use crate::SourceFile;

/// A finding of `rule` at `line` (column 1) of `file`.
///
/// # Panics
/// Never for the files a rule gets: the operator refuses a file whose path is no place (`SourceFile::has_valid_path`) before the rule runs, and
/// a rule name is a constant of the rule (its test builds every finding).
pub fn at_line(file: &SourceFile, line: usize, level: Level, rule: &str, text: &str) -> Finding {
    let line = u32::try_from(line).unwrap_or(u32::MAX).max(1);
    let start = Position::new(line, 1).expect("a line from 1 and column 1");
    let place = Place::new(file.path(), start, None)
        .expect("the operator refuses a path that is no place before the rule runs");
    Finding {
        place,
        level,
        rule: Rule::parse(rule).expect("a constant rule name"),
        text: text.to_owned(),
        fix: None,
    }
}
