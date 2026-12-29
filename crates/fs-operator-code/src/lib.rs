//! Pattern: Operator kind `Check` – each rule of the coding rules checker is one pure operator: a source file (path and text) in, the list of findings out.
//!
//! A rule never reads a file: the host hands over the text. A rule that does not read the kind of file it gets (a `.toml`, a file outside
//! `src/`) answers "no opinion" (`Outcome::Nothing`), which is NOT a clean file and never passes a gate. A finding is data: an empty list is a
//! clean file.
//!
//! The rules (the names are registry keys): `file-length`, `module-doc`, `pattern-line`, `no-logic-in-lib`, `code-in-program`, `german-word-in-name` (over a word list handed in as data), `security-floor` (over the floor rows handed in as data), `licence-policy` (over the known and the allowed licence ids handed in as data).
//!
//! The crate depends on `fs-core-operators` and `fs-object-finding` among the FreeSynergy crates.

#![deny(missing_docs)]
#![warn(clippy::pedantic)]

#[macro_use]
mod check_rule;
mod file_length;
mod finding;
mod floor_data;
mod german_words;
mod lib_logic;
mod licence_policy;
mod module_doc;
mod pattern_line;
mod program_code;
mod security_floor;
mod source;

pub use file_length::{FILE_HARD_LIMIT, FILE_SOFT_LIMIT, FileLength};
pub use floor_data::{FloorRow, parse_floor};
pub use german_words::GermanWords;
pub use lib_logic::NoLogicInLib;
pub use licence_policy::{LicencePolicy, ListDifference, compare_with_spdx_crate};
pub use module_doc::ModuleDoc;
pub use pattern_line::PatternLine;
pub use program_code::CodeInProgram;
pub use security_floor::SecurityFloor;
pub use source::SourceFile;
