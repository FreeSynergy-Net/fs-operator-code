//! The rule `commit-identity`: author AND committer address of every commit of the range equal the allowed address. Names are not judged.
//! The allowed address is DATA handed to the rule (never read from the environment: a caller must not be able to loosen the gate). A
//! finding names the place `history/<first 12 hex of the hash>` and says which side differs, never the address.
//!
//! Pattern: Check (pure rule over a commit list) with its data as a constructor argument; no `Default`: a rule without an address cannot exist.

use fs_core_operators::{Check, Operator, Outcome};
use fs_object_finding::{Finding, Level, Place, Position, Rule};

use crate::CommitList;

/// The rule `commit-identity`, over the one allowed address.
#[derive(Clone, Debug)]
pub struct CommitIdentity {
    allowed: String,
}

impl CommitIdentity {
    /// The rule for `allowed` (compared in lower case); `None` for an empty address.
    #[must_use]
    pub fn new(allowed: &str) -> Option<Self> {
        let allowed = allowed.trim().to_lowercase();
        (!allowed.is_empty()).then_some(Self { allowed })
    }

    fn finding(hash: &str, text: &str) -> Option<Finding> {
        let path = format!("history/{}", hash.get(..12)?);
        Some(Finding {
            place: Place::new(&path, Position::new(1, 1).ok()?, None).ok()?,
            level: Level::Error,
            rule: Rule::parse("commit-identity").ok()?,
            text: text.to_owned(),
            fix: None,
        })
    }
}

impl Operator for CommitIdentity {
    type Input = CommitList;
    type Yes = Vec<Finding>;

    fn name(&self) -> &'static str {
        "commit-identity"
    }

    fn version(&self) -> u32 {
        1
    }

    fn decide(&self, input: &CommitList) -> Outcome<Self::Yes> {
        let mut found = Vec::new();
        for commit in input.lines() {
            for (address, text) in [
                (&commit.author, "author-address-differs"),
                (&commit.committer, "committer-address-differs"),
            ] {
                if address.to_lowercase() != self.allowed {
                    match Self::finding(&commit.hash, text) {
                        Some(finding) => found.push(finding),
                        None => return Outcome::no(self.name(), "finding-bad"),
                    }
                }
            }
        }
        Outcome::Yes(found)
    }
}

impl Check<Finding> for CommitIdentity {}
