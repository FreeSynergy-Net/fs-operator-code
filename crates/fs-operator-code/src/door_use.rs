//! The rule `door-use`: the settings write doors and the run seat of a connection are used only where the exception list says so.
//!
//! Pattern: Check (pure rule over the evidence of a lint run) with its data as constructor arguments (the exceptions and the repository name);
//! no `Default`. The words of the old gate become findings: a use that is not let through, a guarded path that does not resolve, a package
//! the list did not reach and a counted entry that finds more is an error (`door-use`, `door-unresolved`, `door-silent`); an entry that finds
//! fewer or nothing is a warning (`door-stale`); a known open site and a path that older versions lack are notes (`door-open`, `door-not-yet`).

use std::collections::BTreeMap;

use fs_core_operators::{Check, Operator, Outcome};
use fs_object_finding::{Finding, Level, Place, Position, Rule};

use crate::door_evidence::{DoorEvidence, DoorUse};
use crate::door_exceptions::{Counted, DoorExceptions};

/// The rule `door-use`, over the exception list and the name of the repository it judges.
#[derive(Clone, Debug)]
pub struct DoorUses {
    exceptions: DoorExceptions,
    repo: String,
}

fn finding(
    file: &str,
    line: u32,
    column: u32,
    level: Level,
    rule: &str,
    text: &str,
) -> Option<Finding> {
    Some(Finding {
        place: Place::new(file, Position::new(line.max(1), column.max(1)).ok()?, None).ok()?,
        level,
        rule: Rule::parse(rule).ok()?,
        text: text.to_owned(),
        fix: None,
    })
}

impl DoorUses {
    /// The rule for `repo` (its name as the list spells it); `None` for an empty name.
    #[must_use]
    pub fn new(exceptions: DoorExceptions, repo: &str) -> Option<Self> {
        let repo = repo.trim().to_owned();
        (!repo.is_empty()).then_some(Self { exceptions, repo })
    }

    fn held(&self, found: &DoorUse) -> bool {
        self.exceptions.holders.iter().any(|holder| {
            holder.repo == self.repo
                && holder.package == found.package
                && holder.paths.contains(&found.path)
        })
    }

    /// The findings about the paths that do not resolve and the packages that did not report.
    fn global(&self, evidence: &DoorEvidence, out: &mut Vec<Option<Finding>>) {
        let manifest = |level, rule, text: &str| finding("Cargo.toml", 1, 1, level, rule, text);
        for package in &evidence.silent {
            out.push(manifest(Level::Error, "door-silent", package));
        }
        for path in &evidence.unresolved {
            let krate = path
                .split("::")
                .next()
                .unwrap_or_default()
                .replace('_', "-");
            let version = evidence.versions.get(&krate);
            let older = self
                .exceptions
                .not_yet
                .iter()
                .any(|entry| &entry.path == path && version.is_some_and(|v| v < &entry.below));
            let (level, rule) = if older {
                (Level::Note, "door-not-yet")
            } else {
                (Level::Error, "door-unresolved")
            };
            out.push(manifest(level, rule, path));
        }
    }

    fn judge(&self, evidence: &DoorEvidence) -> Vec<Option<Finding>> {
        let mut out = Vec::new();
        self.global(evidence, &mut out);
        let mut by_place: BTreeMap<(&str, &str), Vec<&DoorUse>> = BTreeMap::new();
        for found in evidence.uses.iter().filter(|found| !self.held(found)) {
            by_place
                .entry((&found.file, &found.path))
                .or_default()
                .push(found);
        }
        let mut counted: Vec<&Counted> = self
            .exceptions
            .allowed
            .iter()
            .chain(&self.exceptions.open)
            .filter(|entry| entry.repo == self.repo)
            .collect();
        for ((file, path), uses) in by_place {
            let matching: Vec<&Counted> = counted
                .iter()
                .filter(|entry| entry.file == file && entry.path == path)
                .copied()
                .collect();
            let allowed: usize = matching.iter().map(|entry| entry.count).sum();
            if uses.len() > allowed {
                for found in &uses {
                    out.push(finding(
                        file,
                        found.line,
                        found.column,
                        Level::Error,
                        "door-use",
                        path,
                    ));
                }
            } else if uses.len() < allowed {
                out.push(finding(file, 1, 1, Level::Warning, "door-stale", path));
            }
            for entry in matching.iter().filter(|entry| !entry.removed_by.is_empty()) {
                out.push(finding(file, 1, 1, Level::Note, "door-open", &entry.path));
            }
            counted.retain(|entry| !(entry.file == file && entry.path == path));
        }
        // an entry without any use is said, never red: the sites go away when the work lands, before the list is lowered
        for entry in counted {
            out.push(finding(
                &entry.file,
                1,
                1,
                Level::Warning,
                "door-stale",
                &entry.path,
            ));
        }
        out
    }
}

impl Operator for DoorUses {
    type Input = DoorEvidence;
    type Yes = Vec<Finding>;

    fn name(&self) -> &'static str {
        "door-use"
    }

    fn version(&self) -> u32 {
        1
    }

    fn decide(&self, input: &DoorEvidence) -> Outcome<Self::Yes> {
        match self.judge(input).into_iter().collect::<Option<Vec<_>>>() {
            Some(list) => Outcome::Yes(list),
            None => Outcome::no(self.name(), "finding-bad"),
        }
    }
}

impl Check<Finding> for DoorUses {}
