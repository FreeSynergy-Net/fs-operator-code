//! The rule `licence-policy`: the licence of a crate or workspace manifest is a valid SPDX expression, every licence it names is KNOWN (a file
//! of the licence data) and ALLOWED (a row of the policy). Both lists are data handed to the rule: the known ids come from the licence data
//! (`fs-data-licenses`), the allowed ids from the policy object of `fs-module-licenses`. A manifest without `[package]` or `[workspace.package]`
//! (a virtual workspace, a file that only inherits) has no opinion; `license.workspace = true` is read from `[workspace.package]` of the same
//! file when there is one, else no opinion (the host passes the root manifest, too).
//!
//! Pattern: Check (pure rule over a source file) with its data (known ids, allowed ids) as constructor arguments.

use std::collections::BTreeSet;

use fs_core_operators::{Check, Operator, Outcome};
use fs_object_finding::{Finding, Level};
use fs_object_license_expression::LicenseExpression;
use toml::{Table, Value};

use crate::SourceFile;
use crate::finding::at_line;

/// The rule `licence-policy`, over the known and the allowed ids it was given.
#[derive(Clone, Debug, Default)]
pub struct LicencePolicy {
    known: BTreeSet<String>,
    allowed: BTreeSet<String>,
}

impl LicencePolicy {
    /// The rule over `known` (the SPDX ids of the licence data) and `allowed` (the ids the policy admits).
    #[must_use]
    pub fn new<'a>(
        known: impl IntoIterator<Item = &'a str>,
        allowed: impl IntoIterator<Item = &'a str>,
    ) -> Self {
        Self {
            known: known.into_iter().map(str::to_owned).collect(),
            allowed: allowed.into_iter().map(str::to_owned).collect(),
        }
    }
}

/// What the manifest says about its licence.
enum Declared<'a> {
    /// No `[package]` and no `[workspace.package]`, or an inherited licence with nothing to inherit from in this file.
    NoOpinion,
    /// `license = "<expression>"`.
    Expression(&'a str),
    /// Only `license-file`.
    FileOnly,
    /// Neither.
    Nothing,
}

fn declared(manifest: &Table) -> Declared<'_> {
    let package = manifest.get("package").and_then(Value::as_table);
    let workspace = manifest
        .get("workspace")
        .and_then(Value::as_table)
        .and_then(|workspace| workspace.get("package"))
        .and_then(Value::as_table);
    let Some(section) = package.or(workspace) else {
        return Declared::NoOpinion;
    };
    match section.get("license") {
        Some(Value::String(expression)) => Declared::Expression(expression),
        Some(Value::Table(inherit)) if inherit.get("workspace") == Some(&Value::Boolean(true)) => {
            match workspace
                .and_then(|w| w.get("license"))
                .and_then(Value::as_str)
            {
                Some(expression) => Declared::Expression(expression),
                None => Declared::NoOpinion,
            }
        }
        _ if section.contains_key("license-file") => Declared::FileOnly,
        _ => Declared::Nothing,
    }
}

impl LicencePolicy {
    fn findings(&self, file: &SourceFile, expression: &str) -> Vec<Finding> {
        let report = |text: &str| at_line(file, 1, Level::Error, "licence-policy", text);
        let Ok(parsed) = LicenseExpression::parse(expression) else {
            return vec![report("expression-bad")];
        };
        let mut found = Vec::new();
        for id in parsed.license_ids() {
            if !self.known.contains(&id) {
                found.push(report("licence-unknown"));
            } else if !self.allowed.contains(&id) {
                found.push(report("licence-not-allowed"));
            }
        }
        found
    }
}

impl Operator for LicencePolicy {
    type Input = SourceFile;
    type Yes = Vec<Finding>;

    fn name(&self) -> &'static str {
        "licence-policy"
    }

    fn version(&self) -> u32 {
        1
    }

    fn decide(&self, input: &SourceFile) -> Outcome<Self::Yes> {
        if !input.has_valid_path() {
            return Outcome::no(self.name(), "path-bad");
        }
        if input.name() != "Cargo.toml" {
            return Outcome::Nothing;
        }
        let Ok(manifest) = input.text().parse::<Table>() else {
            return Outcome::no(self.name(), "unreadable");
        };
        match declared(&manifest) {
            Declared::NoOpinion => Outcome::Nothing,
            Declared::Expression(text) => Outcome::Yes(self.findings(input, text)),
            Declared::FileOnly => Outcome::Yes(vec![at_line(
                input,
                1,
                Level::Error,
                "licence-policy",
                "no-expression",
            )]),
            Declared::Nothing => Outcome::Yes(vec![at_line(
                input,
                1,
                Level::Error,
                "licence-policy",
                "licence-missing",
            )]),
        }
    }
}

impl Check<Finding> for LicencePolicy {}

/// The strict cross test: the ids the licence data holds against the ids the `spdx` crate carries (the same list version is the point: a
/// repo of licences that is ahead of or behind the reader gives expressions the reader refuses or data nobody can name).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ListDifference {
    /// Ids of the data that the `spdx` crate does not know (the crate is behind).
    pub only_in_data: Vec<String>,
    /// Ids the `spdx` crate knows that the data does not hold (the data is behind or incomplete).
    pub only_in_crate: Vec<String>,
}

impl ListDifference {
    /// True when the two lists are the same set.
    #[must_use]
    pub fn is_equal(&self) -> bool {
        self.only_in_data.is_empty() && self.only_in_crate.is_empty()
    }
}

/// Compares `data_ids` with the licence ids of the `spdx` crate.
#[must_use]
pub fn compare_with_spdx_crate<'a>(data_ids: impl IntoIterator<Item = &'a str>) -> ListDifference {
    let data: BTreeSet<&str> = data_ids.into_iter().collect();
    let krate: BTreeSet<&str> = spdx::identifiers::LICENSES
        .iter()
        .map(|license| license.name)
        .collect();
    ListDifference {
        only_in_data: data.difference(&krate).map(|id| (*id).to_owned()).collect(),
        only_in_crate: krate.difference(&data).map(|id| (*id).to_owned()).collect(),
    }
}
