//! One run of the gate: the list, the guard clause, the two rules.
//!
//! Pattern: Facade – one call joins the central list, the switches, the clippy run, the graph and the two rules.

use std::path::PathBuf;

use fs_core_operators::{Operator, Outcome};
use fs_object_finding::Finding;
use fs_operator_code::{DoorEvidence, DoorExceptions, DoorUses, TestOnlyFeatures};

use crate::list::CentralList;
use crate::{clippy, graph, switches};

/// What one run checks.
#[derive(Clone, Debug)]
pub struct Options {
    /// The workspace root of the repo under test.
    pub root: PathBuf,
    /// The folder with the central `clippy.toml`, `allow.toml` and `features.toml`.
    pub conf: PathBuf,
    /// The name of the repo (key of the exception list).
    pub repo: String,
    /// Only these packages (empty = the whole workspace).
    pub packages: Vec<String>,
    /// Add `--locked`.
    pub locked: bool,
}

fn read(path: &std::path::Path) -> Result<String, String> {
    std::fs::read_to_string(path).map_err(|why| format!("{}: {why}", path.display()))
}

fn answer(outcome: Outcome<Vec<Finding>>, rule: &str) -> Result<Vec<Finding>, String> {
    match outcome {
        Outcome::Yes(found) => Ok(found),
        _ => Err(format!("the rule {rule} gave no answer")),
    }
}

/// Runs the gate once and gives the findings of both rules.
///
/// # Errors
/// The gate could not run (a list unreadable, a switch that turns clippy off, cargo failed, a rule refused): never green.
pub fn check(options: &Options) -> Result<Vec<Finding>, String> {
    let list = CentralList::read(&options.conf.join("clippy.toml"))?;
    let exceptions = DoorExceptions::parse(&read(&options.conf.join("allow.toml"))?)?;
    let features = TestOnlyFeatures::parse(&read(&options.conf.join("features.toml"))?)?;
    switches::refuse(&options.root)?;
    let meta = clippy::metadata(options)?;
    let mut found = answer(
        features.decide(&graph::feature_graph(&meta)?),
        "test-only-feature",
    )?;
    let evidence = clippy::run(options, &list, &meta)?.unwrap_or_else(DoorEvidence::default);
    let doors = DoorUses::new(exceptions, &options.repo).ok_or("the repo name is empty")?;
    found.extend(answer(doors.decide(&evidence), "door-use")?);
    Ok(found)
}
