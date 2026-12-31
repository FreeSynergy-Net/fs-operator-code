//! What the caller says about the run: the kind of repository and the data of the rules that need data.
//!
//! Pattern: Value object – plain data; every rule whose data is `None` is reported as not run.

use fs_operator_code::{BlincApproval, CommitList, FloorRow};

use crate::FrozenRead;

/// The settings of one run.
#[derive(Clone, Debug, Default)]
pub struct Settings {
    /// The checkout is a PROGRAM repository (bare name `fs-<name>`): the rule `code-in-program` runs over every file.
    pub program: bool,
    /// The checkout is a migrated program that takes Blinc only through `fs-components` (switch `blinc = "components-only"`, not the
    /// `fs-components` repository itself): the rule `blinc-patch` runs.
    pub blinc_program: bool,
    /// The SPDX ids of the licence data (rule `licence-policy`), with the allowed ids and the known exceptions.
    pub licences: Option<Licences>,
    /// The floor rows (rule `security-floor`).
    pub floor: Option<Vec<FloorRow>>,
    /// The words of the rule `german-word-in-name`.
    pub german_words: Option<Vec<String>>,
    /// The allowed address and the commits of the range (rule `commit-identity`).
    pub identity: Option<Identity>,
    /// The approved Blinc sources and today's date (rule `blinc-lock`).
    pub blinc: Option<BlincApproval>,
    /// The frozen folders (read from `locks/`, with the lock files that were refused): the rule `pattern-line` is not asked of a file below one.
    pub frozen: FrozenRead,
}

/// The data of the rule `commit-identity`.
#[derive(Clone, Debug)]
pub struct Identity {
    /// The one allowed address.
    pub address: String,
    /// The commits of the range, read from the history.
    pub commits: CommitList,
}

/// The three lists of the licence rule.
#[derive(Clone, Debug)]
pub struct Licences {
    /// Known licence ids.
    pub known: Vec<String>,
    /// Allowed licence ids.
    pub allowed: Vec<String>,
    /// Known exception ids.
    pub exceptions: Vec<String>,
}
