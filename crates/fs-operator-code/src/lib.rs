//! Pattern: Operator kind `Check` – each rule of the coding rules checker is one pure operator: a source file (path and text) in, the list of findings out.
//!
//! A rule never reads a file: the host hands over the text. A rule that does not read the kind of file it gets (a `.toml`, a file outside
//! `src/`) answers "no opinion" (`Outcome::Nothing`), which is NOT a clean file and never passes a gate. A finding is data: an empty list is a
//! clean file.
//!
//! The rules (the names are registry keys): `file-length`, `module-doc`, `pattern-line`, `no-logic-in-lib`.
//!
//! The crate depends on `fs-core-operators` and `fs-object-finding` among the FreeSynergy crates.

#![deny(missing_docs)]
#![warn(clippy::pedantic)]

mod file_length;
mod finding;
mod lib_logic;
mod module_doc;
mod pattern_line;
mod source;

pub use file_length::{FILE_HARD_LIMIT, FILE_SOFT_LIMIT, FileLength};
pub use lib_logic::NoLogicInLib;
pub use module_doc::ModuleDoc;
pub use pattern_line::PatternLine;
pub use source::SourceFile;

/// One rule as a plain description of what it checks: the registry key and what a file needs to be read by it.
macro_rules! check_rule {
    ($rule:ident, $name:literal, $apply:path) => {
        impl fs_core_operators::Operator for $rule {
            type Input = crate::SourceFile;
            type Yes = Vec<fs_object_finding::Finding>;

            fn name(&self) -> &str {
                $name
            }

            fn version(&self) -> u32 {
                1
            }

            fn decide(&self, input: &crate::SourceFile) -> fs_core_operators::Outcome<Self::Yes> {
                match $apply(input) {
                    Some(list) => fs_core_operators::Outcome::Yes(list),
                    None => fs_core_operators::Outcome::Nothing,
                }
            }
        }

        impl fs_core_operators::Check<fs_object_finding::Finding> for $rule {}
    };
}
pub(crate) use check_rule;
