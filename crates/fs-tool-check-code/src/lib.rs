//! `fs-tool-check-code`: the host of the code checks. It reads a checkout (bounded), hands every file to the rules of `fs-operator-code` and
//! reports the findings; it has no rule of its own. The caller gives the data the rules need (licence ids, floor rows, word list) as plain
//! files; a rule whose data was not given is named as NOT RUN, never passed silently.
//!
//! Pattern: Host (reads the disk, the rules stay pure) with a Value report.

#![deny(missing_docs)]
#![warn(clippy::pedantic)]

mod frozen;
mod git;
mod ids;
mod report;
mod run;
mod settings;
mod walk;

pub use frozen::{FrozenRead, read_frozen};
pub use git::read_commits;
pub use ids::read_ids;
pub use report::{Line, Report};
pub use run::check_files;
pub use settings::{Identity, Licences, Settings};
pub use walk::{Checkout, MAX_FILE_BYTES, MAX_FILES, read_checkout};
