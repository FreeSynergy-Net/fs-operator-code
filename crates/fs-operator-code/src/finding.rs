//! The one way a rule makes a finding: the place, the level, the rule name and the message key.
//!
//! Pattern: Factory function – a rule names its parts, this builds the value; the names it passes are constants of the rule, so a failure
//! here is a bug of the rule and shows in its test.

use fs_object_finding::{Finding, Level, Place, Position, Rule};

use crate::SourceFile;

/// A finding of `rule` at `line` (column 1) of `file`.
///
/// # Panics
/// Never for a rule name and a path that the tests of the rule use: a path the host sends must be a relative path (`Place::new`), a rule
/// name is a constant. A bad path gives the finding place `invalid-path:1:1` instead of a panic.
pub fn at_line(file: &SourceFile, line: usize, level: Level, rule: &str, text: &str) -> Finding {
    let line = u32::try_from(line).unwrap_or(u32::MAX).max(1);
    let start = Position::new(line, 1).expect("a line from 1 and column 1");
    let place = Place::new(file.path(), start, None)
        .unwrap_or_else(|_| Place::new("invalid-path", start, None).expect("a fixed path"));
    Finding {
        place,
        level,
        rule: Rule::parse(rule).expect("a constant rule name"),
        text: text.to_owned(),
        fix: None,
    }
}
