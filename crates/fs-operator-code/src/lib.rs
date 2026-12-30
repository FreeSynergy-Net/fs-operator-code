//! Pattern: Operator kind `Check` – each rule of the coding rules checker is one pure operator: a source file (path and text) in, the list of findings out.
//!
//! A rule never reads a file: the host hands over the text. A rule that does not read the kind of file it gets (a `.toml`, a file outside
//! `src/`) answers "no opinion" (`Outcome::Nothing`), which is NOT a clean file and never passes a gate. A finding is data: an empty list is a
//! clean file.
//!
//! The rules (the names are registry keys): `file-length`, `module-doc`, `pattern-line`, `no-logic-in-lib`, `code-in-program`, `german-word-in-name` (over a word list handed in as data), `lock-sources` (one version and one source of each library of a list in a lock), `blinc-lock` (over the approved Blinc sources handed in as data), `blinc-patch` (manifests and cargo configs of a program that takes Blinc only through `fs-components`), `commit-identity` (over a `CommitList` and the one allowed address), `security-floor` (over the floor rows handed in as data), `licence-policy` (over the known and the allowed licence ids handed in as data). The checks over the output of a build tool run (input `CommandReport`: the host runs the command and hands over the text): `format-diff` (`cargo fmt --check`), `clippy-lints` (`cargo clippy --message-format=json`), `test-failures` (`cargo test` or `cargo nextest run`), `test-only-feature` (a rule over a `FeatureGraph`: a feature of a list that only tests may switch on is switched on only by `[dev-dependencies]`), `door-use` (a rule over `DoorEvidence`, the uses of the guarded doors found by a lint run, judged against `DoorExceptions`), `bin-build` (`cargo build -p <crate> --bins --message-format=short` of a binary crate with default features only).
//! The frozen folders (`FrozenLock`, `FrozenFolders`, `folder_hash`): a folder with a lock file whose hash still matches is exempt from `pattern-line` only; the host lists the folder and asks `covers` before it applies that one rule.
//!
//! The crate depends on `fs-core-operators` and `fs-object-finding` among the FreeSynergy crates.

#![deny(missing_docs)]
#![warn(clippy::pedantic)]

#[macro_use]
mod check_rule;
#[macro_use]
mod command_check;
mod bin_build;
mod blinc_approval;
mod blinc_lock;
mod blinc_patch;
mod clippy_lints;
mod command_report;
mod commit_identity;
mod commit_list;
mod door_evidence;
mod door_exceptions;
mod door_use;
mod feature_graph;
mod file_length;
mod finding;
mod floor_data;
mod format_diff;
mod frozen_folder;
mod german_words;
mod lib_logic;
mod licence_policy;
mod lock_sources;
mod module_doc;
mod pattern_line;
mod program_code;
mod security_floor;
mod source;
mod test_failures;
mod test_only_features;

pub use bin_build::BinBuild;
pub use blinc_approval::{BlincApproval, CoreEntry, EXTRA_NAMES, ExtraEntry};
pub use blinc_lock::BlincLock;
pub use blinc_patch::BlincPatch;
pub use clippy_lints::ClippyLints;
pub use command_report::CommandReport;
pub use commit_identity::CommitIdentity;
pub use commit_list::{CommitLine, CommitList};
pub use door_evidence::{DoorEvidence, DoorUse};
pub use door_exceptions::{Counted, DoorExceptions, Holder, NotYet};
pub use door_use::DoorUses;
pub use feature_graph::{
    DependencyDeclaration, DependencyKind, FeatureGraph, PackageInfo, WorkspaceEntry,
};
pub use file_length::{FILE_HARD_LIMIT, FILE_SOFT_LIMIT, FileLength};
pub use floor_data::{FloorRow, parse_floor};
pub use format_diff::FormatDiff;
pub use frozen_folder::{FrozenFolders, FrozenLock, folder_hash};
pub use german_words::GermanWords;
pub use lib_logic::NoLogicInLib;
pub use licence_policy::{LicencePolicy, ListDifference, compare_with_spdx_crate};
pub use lock_sources::LockSources;
pub use module_doc::ModuleDoc;
pub use pattern_line::PatternLine;
pub use program_code::CodeInProgram;
pub use security_floor::SecurityFloor;
pub use source::SourceFile;
pub use test_failures::TestFailures;
pub use test_only_features::TestOnlyFeatures;
