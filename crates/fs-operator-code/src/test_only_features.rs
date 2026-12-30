//! The rule `test-only-feature`: a feature that only tests may switch on (a list of package and feature pairs) is switched on only by
//! `[dev-dependencies]`: not by a normal, build or target dependency, not by `[workspace.dependencies]`, and not through `default`.
//!
//! Pattern: Check (pure rule over a `FeatureGraph`) with its data as a constructor argument; no `Default`: a rule with an empty list cannot
//! exist. The list grows over the graph until it stops: a feature that forwards a listed one is listed too.

use std::collections::BTreeSet;

use fs_core_operators::{Check, Operator, Outcome};
use fs_object_finding::{Finding, Level, Place, Position, Rule};
use toml::{Table, Value};

use crate::feature_graph::{DependencyDeclaration, DependencyKind, FeatureGraph, PackageInfo};

/// The rule `test-only-feature`, over the pairs (package, feature) that only tests may switch on.
#[derive(Clone, Debug)]
pub struct TestOnlyFeatures {
    pairs: BTreeSet<(String, String)>,
}

impl TestOnlyFeatures {
    /// Reads the list: `[[feature]]` rows with `package`, `feature` and a `reason`.
    ///
    /// # Errors
    /// The text is no TOML, a row lacks a key or has an unknown one, or no feature is listed (that is never "nothing is guarded").
    pub fn parse(source: &str) -> Result<Self, String> {
        let table: Table = toml::from_str(source).map_err(|why| why.to_string())?;
        if let Some(key) = table.keys().find(|key| key.as_str() != "feature") {
            return Err(format!("unknown key `{key}`"));
        }
        let rows = table
            .get("feature")
            .and_then(Value::as_array)
            .ok_or("no `[[feature]]` row")?;
        let mut pairs = BTreeSet::new();
        for row in rows {
            let row = row.as_table().ok_or("a feature row is no table")?;
            if let Some(key) = row
                .keys()
                .find(|k| !["package", "feature", "reason"].contains(&k.as_str()))
            {
                return Err(format!("unknown key `{key}`"));
            }
            let text = |key: &str| {
                row.get(key)
                    .and_then(Value::as_str)
                    .filter(|value| !value.trim().is_empty())
                    .map(str::to_owned)
                    .ok_or_else(|| format!("`{key}` is missing or empty"))
            };
            text("reason")?;
            pairs.insert((text("package")?, text("feature")?));
        }
        if pairs.is_empty() {
            return Err("no feature listed".to_owned());
        }
        Ok(Self { pairs })
    }

    fn holds(grown: &BTreeSet<(String, String)>, package: &str, feature: &str) -> bool {
        grown.contains(&(package.to_owned(), feature.to_owned()))
    }

    /// The first of the requested features of `package` that is listed (`default` counts when it is on).
    fn requested<'a>(
        grown: &BTreeSet<(String, String)>,
        package: &str,
        features: impl IntoIterator<Item = &'a str>,
        default_on: bool,
    ) -> Option<&'a str> {
        features
            .into_iter()
            .chain(default_on.then_some("default"))
            .find(|feature| Self::holds(grown, package, feature))
    }

    fn declared<'a>(
        grown: &BTreeSet<(String, String)>,
        d: &'a DependencyDeclaration,
    ) -> Option<&'a str> {
        Self::requested(
            grown,
            &d.name,
            d.features.iter().map(String::as_str),
            d.uses_default,
        )
    }

    /// One entry of a feature list: `f`, `dep:d`, `d/f` or `d?/f`.
    fn switches_on(grown: &BTreeSet<(String, String)>, package: &PackageInfo, entry: &str) -> bool {
        let (name, feature, activates) = if let Some(name) = entry.strip_prefix("dep:") {
            (name, None, true)
        } else if let Some((name, feature)) = entry.split_once('/') {
            match name.strip_suffix('?') {
                Some(weak) => (weak, Some(feature), false),
                None => (name, Some(feature), true),
            }
        } else {
            return Self::holds(grown, &package.name, entry);
        };
        package
            .dependencies
            .iter()
            .filter(|d| d.kind != DependencyKind::Development)
            .filter(|d| d.rename.as_deref().unwrap_or(&d.name) == name)
            .any(|d| {
                feature.is_some_and(|f| Self::holds(grown, &d.name, f))
                    || (activates && Self::declared(grown, d).is_some())
            })
    }

    /// The list plus every feature that forwards a listed one, over all packages, until nothing changes.
    fn grown(&self, packages: &[PackageInfo]) -> BTreeSet<(String, String)> {
        let mut grown = self.pairs.clone();
        loop {
            let mut found = Vec::new();
            for package in packages {
                for (feature, entries) in &package.features {
                    if !Self::holds(&grown, &package.name, feature)
                        && entries
                            .iter()
                            .any(|entry| Self::switches_on(&grown, package, entry))
                    {
                        found.push((package.name.clone(), feature.clone()));
                    }
                }
            }
            if found.is_empty() {
                return grown;
            }
            grown.extend(found);
        }
    }

    fn judge(&self, graph: &FeatureGraph) -> Vec<Option<Finding>> {
        let grown = self.grown(&graph.packages);
        let mut out = Vec::new();
        let at = |file: &str, rule: &str, text: &str| {
            Some(Finding {
                place: Place::new(file, Position::new(1, 1).ok()?, None).ok()?,
                level: Level::Error,
                rule: Rule::parse(rule).ok()?,
                text: text.to_owned(),
                fix: None,
            })
        };
        for package in graph.packages.iter().filter(|package| package.member) {
            for d in package
                .dependencies
                .iter()
                .filter(|d| d.kind != DependencyKind::Development)
            {
                if let Some(feature) = Self::declared(&grown, d) {
                    out.push(at(
                        &package.manifest,
                        "test-only-feature",
                        &format!("{}/{feature}", d.name),
                    ));
                }
            }
            if Self::requested(&grown, &package.name, [], true).is_some() {
                out.push(at(&package.manifest, "test-only-default", &package.name));
            }
        }
        for entry in &graph.workspace {
            let listed = entry.features.iter().map(String::as_str);
            if let Some(feature) = Self::requested(&grown, &entry.package, listed, entry.default_on)
            {
                out.push(at(
                    "Cargo.toml",
                    "test-only-feature",
                    &format!("{}/{feature}", entry.package),
                ));
            }
        }
        out
    }
}

impl Operator for TestOnlyFeatures {
    type Input = FeatureGraph;
    type Yes = Vec<Finding>;

    fn name(&self) -> &'static str {
        "test-only-feature"
    }

    fn version(&self) -> u32 {
        1
    }

    fn decide(&self, input: &FeatureGraph) -> Outcome<Self::Yes> {
        match self.judge(input).into_iter().collect::<Option<Vec<_>>>() {
            Some(list) => Outcome::Yes(list),
            None => Outcome::no(self.name(), "finding-bad"),
        }
    }
}

impl Check<Finding> for TestOnlyFeatures {}
