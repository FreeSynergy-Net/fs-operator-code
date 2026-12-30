//! The rule `blinc-lock`: the root `Cargo.lock` may carry Blinc only from an approved source. A package is Blinc when its name starts with
//! `blinc` or its source names Blinc (any case, any fork). CORE packages need exactly the mirror URL with an approved `<tag>` and its full
//! commit; the four EXTRA crates need their own URL and tag. Crates.io, path, rev and branch sources, forks, two Blinc sources in one lock and
//! an expired approval are findings. A lock without Blinc is clean; any other file has no opinion.
//!
//! Pattern: Check (pure rule over a source file) with the approval as a constructor argument. A finding names no package (message keys only).

use std::collections::BTreeSet;

use fs_core_operators::{Check, Operator, Outcome};
use fs_object_finding::{Finding, Level};
use toml::{Table, Value};

use crate::SourceFile;
use crate::blinc_approval::{BlincApproval, EXTRA_NAMES, extra_tag_version};
use crate::finding::at_line;

const MIRROR: &str = "https://github.com/FreeSynergy-Net/Blinc";
/// The dead organisation's address: still accepted until the end of this day, red after.
const OLD_MIRROR: &str = "https://github.com/FreeSynergy/Blinc";
const OLD_MIRROR_LAST_DAY: &str = "2026-12-31";
const EXTRA_ORGANISATION: &str = "https://github.com/FreeSynergy-Net";

/// The rule `blinc-lock`, over the approval it was given.
#[derive(Clone, Debug)]
pub struct BlincLock {
    approval: BlincApproval,
}

impl BlincLock {
    /// The rule over `approval` (there is no default: a rule without an approval would approve nothing or everything).
    #[must_use]
    pub const fn new(approval: BlincApproval) -> Self {
        Self { approval }
    }

    /// `(url, tag, sha)` of a source `git+<url>?tag=<tag>#<sha>`.
    fn split(source: &str) -> Option<(&str, &str, &str)> {
        let (head, sha) = source.strip_prefix("git+")?.split_once('#')?;
        let (url, tag) = head.split_once("?tag=")?;
        (!tag.contains(['&', '?'])).then_some((url, tag, sha))
    }

    fn core_ok(&self, source: &str) -> bool {
        let Some((url, tag, sha)) = Self::split(source) else {
            return false;
        };
        let url_ok = url == MIRROR
            || (url == OLD_MIRROR && self.approval.today.as_str() <= OLD_MIRROR_LAST_DAY);
        url_ok
            && self
                .approval
                .core
                .iter()
                .any(|e| e.tag == tag && e.sha == sha && !self.approval.expired(e.expires.as_ref()))
    }

    fn extra_ok(&self, name: &str, version: &str, source: &str) -> bool {
        let Some((url, tag, sha)) = Self::split(source) else {
            return false;
        };
        url == format!("{EXTRA_ORGANISATION}/{name}")
            && extra_tag_version(tag, name) == Some(version)
            && self.approval.extra.iter().any(|e| {
                e.name == name
                    && e.tag == tag
                    && e.sha == sha
                    && !self.approval.expired(e.expires.as_ref())
            })
    }

    fn judge(&self, file: &SourceFile) -> Vec<Finding> {
        let found = |key: &str| at_line(file, 1, Level::Error, "blinc-lock", key);
        let Ok(table) = file.text().parse::<Table>() else {
            return vec![found("lock-not-toml")];
        };
        let mut out: Vec<Finding> = Vec::new();
        let expired = self
            .approval
            .core
            .iter()
            .map(|e| e.expires.as_ref())
            .chain(self.approval.extra.iter().map(|e| e.expires.as_ref()));
        out.extend(
            expired
                .filter(|e| self.approval.expired(*e))
                .map(|_| found("approval-expired")),
        );
        let (mut core_sources, mut extra_sources) = (BTreeSet::new(), BTreeSet::new());
        let packages = match table.get("package") {
            Some(Value::Array(list)) => list.as_slice(),
            _ => &[],
        };
        for package in packages.iter().filter_map(Value::as_table) {
            let text = |key: &str| package.get(key).and_then(Value::as_str).unwrap_or_default();
            let (name, source) = (text("name"), text("source"));
            let is_blinc =
                name.to_lowercase().starts_with("blinc") || source.to_lowercase().contains("blinc");
            if !is_blinc {
                continue;
            }
            let approved = if EXTRA_NAMES.contains(&name) {
                self.extra_ok(name, text("version"), source)
                    .then(|| extra_sources.insert((name.to_owned(), source.to_owned())))
            } else {
                self.core_ok(source)
                    .then(|| core_sources.insert(source.to_owned()))
            };
            if approved.is_none() {
                out.push(found("source-not-approved"));
            }
        }
        let names: BTreeSet<&String> = extra_sources.iter().map(|(name, _)| name).collect();
        out.extend(
            (0..names
                .iter()
                .filter(|n| extra_sources.iter().filter(|(m, _)| m == **n).count() > 1)
                .count())
                .map(|_| found("two-sources")),
        );
        if core_sources.len() > 1 {
            out.push(found("two-sources"));
        }
        out
    }
}

impl Operator for BlincLock {
    type Input = SourceFile;
    type Yes = Vec<Finding>;

    fn name(&self) -> &'static str {
        "blinc-lock"
    }

    fn version(&self) -> u32 {
        1
    }

    fn decide(&self, input: &SourceFile) -> Outcome<Self::Yes> {
        if !input.has_valid_path() {
            return Outcome::no(self.name(), "path-bad");
        }
        // only the root lock is read (nested locks are a stated limit of the old gate too)
        if input.path() != "Cargo.lock" {
            return Outcome::Nothing;
        }
        Outcome::Yes(self.judge(input))
    }
}

impl Check<Finding> for BlincLock {}
