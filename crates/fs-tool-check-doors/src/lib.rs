//! `fs-tool-check-doors`: the host of the doors gate. It runs clippy with the central list of guarded doors, reads the dependency graph and the
//! workspace table, hands both to the rules `door-use` and `test-only-feature` of `fs-operator-code` and reports their findings; it has no rule
//! of its own.
//!
//! Pattern: Host (runs the tools, the rules stay pure) with a value report.

#![deny(missing_docs)]
#![warn(clippy::pedantic)]

mod clippy;
mod graph;
mod list;
mod run;
mod switches;

pub use list::{CANARY, CentralList};
pub use run::{Options, check};
