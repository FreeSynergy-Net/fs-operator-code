//! The rule `licence-policy`: the licence of a crate or workspace manifest is a valid SPDX expression, every licence it names is KNOWN (a file
//! of the licence data) and ALLOWED (a row of the policy). Both lists are data handed to the rule: the known ids come from the licence data
//! (`fs-data-licenses`), the allowed ids from the policy object of `fs-module-licenses`. A manifest without `[package]` or `[workspace.package]`
//! (a virtual workspace, a file that only inherits) has no opinion; a manifest with BOTH sections is judged in both; `license.workspace = true`
//! is read from `[workspace.package]` of the same file when there is one, else no opinion (the host passes the root manifest, too). The
//! exceptions of an expression (`WITH`) must be known exceptions.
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
#[derive(Clone, Debug)]
pub struct LicencePolicy {
    known: BTreeSet<String>,
    allowed: BTreeSet<String>,
    exceptions: BTreeSet<String>,
}

impl LicencePolicy {
    /// The rule over `known` (the SPDX ids of the licence data), `allowed` (the ids the policy admits) and `exceptions` (the SPDX ids of the
    /// licence exceptions of the data, for `GPL-2.0-only WITH Classpath-exception-2.0`). There is no default: an empty policy would call
    /// every licence unknown.
    #[must_use]
    pub fn new<'a>(
        known: impl IntoIterator<Item = &'a str>,
        allowed: impl IntoIterator<Item = &'a str>,
        exceptions: impl IntoIterator<Item = &'a str>,
    ) -> Self {
        Self {
            known: known.into_iter().map(str::to_owned).collect(),
            allowed: allowed.into_iter().map(str::to_owned).collect(),
            exceptions: exceptions.into_iter().map(str::to_owned).collect(),
        }
    }
}

/// What one section of the manifest (`[package]` or `[workspace.package]`) says about its licence.
enum Declared<'a> {
    /// `license = "<expression>"`.
    Expression(&'a str),
    /// Only `license-file`.
    FileOnly,
    /// Neither.
    Nothing,
}

/// What the manifest says: one entry for each section that has an opinion. A manifest with `[package]` AND `[workspace.package]` is judged
/// in both (the workspace licence is real for every member that inherits it). A section that inherits (`license.workspace = true`) is
/// judged through `[workspace.package]` of the same file when there is one, else it has no opinion. Empty = no opinion.
fn declared(manifest: &Table) -> Vec<Declared<'_>> {
    let package = manifest.get("package").and_then(Value::as_table);
    let workspace = manifest
        .get("workspace")
        .and_then(Value::as_table)
        .and_then(|workspace| workspace.get("package"))
        .and_then(Value::as_table);
    let mut all = Vec::new();
    for section in [package, workspace].into_iter().flatten() {
        match section.get("license") {
            Some(Value::String(expression)) => all.push(Declared::Expression(expression)),
            Some(Value::Table(inherit))
                if inherit.get("workspace") == Some(&Value::Boolean(true)) =>
            {
                // the expression of `[workspace.package]` is judged once, by its own section
                if workspace
                    .and_then(|w| w.get("license"))
                    .and_then(Value::as_str)
                    .is_none()
                {
                    continue;
                }
            }
            _ if section.contains_key("license-file") => all.push(Declared::FileOnly),
            _ => all.push(Declared::Nothing),
        }
    }
    all
}

/// The ids of the exceptions an expression names (`<licence> WITH <exception>`).
fn exceptions_of(expression: &str) -> Vec<String> {
    let mut words = expression
        .split(|c: char| c.is_whitespace() || c == '(' || c == ')')
        .filter(|word| !word.is_empty());
    let mut found = Vec::new();
    while let Some(word) = words.next() {
        if word == "WITH"
            && let Some(id) = words.next()
        {
            found.push(id.to_owned());
        }
    }
    found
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
        for id in exceptions_of(expression) {
            if !self.exceptions.contains(&id) {
                found.push(report("exception-unknown"));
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
        let all = declared(&manifest);
        if all.is_empty() {
            return Outcome::Nothing;
        }
        let mut found = Vec::new();
        for section in all {
            match section {
                Declared::Expression(text) => found.extend(self.findings(input, text)),
                Declared::FileOnly => found.push(at_line(
                    input,
                    1,
                    Level::Error,
                    "licence-policy",
                    "no-expression",
                )),
                Declared::Nothing => found.push(at_line(
                    input,
                    1,
                    Level::Error,
                    "licence-policy",
                    "licence-missing",
                )),
            }
        }
        Outcome::Yes(found)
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
