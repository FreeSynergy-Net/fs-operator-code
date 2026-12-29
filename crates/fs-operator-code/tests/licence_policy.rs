//! Rows of the rule `licence-policy` and of the strict cross test with the list of the `spdx` crate.
//!
//! Pattern: Table of cases – a manifest in, the message keys of the findings out, with small lists that stand for the data.

use fs_core_operators::{Operator, Outcome};
use fs_operator_code::{LicencePolicy, SourceFile, compare_with_spdx_crate};

fn rule() -> LicencePolicy {
    LicencePolicy::new(
        ["MIT", "Apache-2.0", "GPL-3.0-only", "BSD-3-Clause"],
        ["MIT", "Apache-2.0"],
        ["Classpath-exception-2.0"],
    )
}

fn keys(manifest: &str) -> Option<Vec<String>> {
    match rule().decide(&SourceFile::new("Cargo.toml", manifest)) {
        Outcome::Yes(list) => Some(list.into_iter().map(|f| f.text).collect()),
        Outcome::Nothing => None,
        other => panic!("a list or no opinion: {:?}", other.forget()),
    }
}

fn package(extra: &str) -> String {
    format!("[package]\nname = \"fs-x\"\nversion = \"0.1.0\"\n{extra}\n")
}

#[test]
fn an_allowed_expression_is_clean() {
    assert_eq!(
        keys(&package("license = \"MIT OR Apache-2.0\"")),
        Some(vec![])
    );
    assert_eq!(keys(&package("license = \"MIT\"")), Some(vec![]));
}

#[test]
fn a_known_but_not_allowed_licence_and_an_unknown_one_are_findings_each() {
    assert_eq!(
        keys(&package("license = \"GPL-3.0-only\"")),
        Some(vec!["licence-not-allowed".to_owned()])
    );
    assert_eq!(
        keys(&package("license = \"MIT OR GPL-3.0-only\"")),
        Some(vec!["licence-not-allowed".to_owned()])
    );
    assert_eq!(
        keys(&package("license = \"ISC\"")),
        Some(vec!["licence-unknown".to_owned()])
    );
    assert_eq!(
        keys(&package("license = \"ISC AND GPL-3.0-only\"")),
        Some(vec![
            "licence-unknown".to_owned(),
            "licence-not-allowed".to_owned()
        ])
    );
}

#[test]
fn a_bad_expression_a_missing_one_and_a_file_only_are_findings() {
    assert_eq!(
        keys(&package("license = \"MIT OR\"")),
        Some(vec!["expression-bad".to_owned()])
    );
    assert_eq!(
        keys(&package("license = \"mit\"")),
        Some(vec!["expression-bad".to_owned()])
    );
    assert_eq!(
        keys(&package("license = \"\"")),
        Some(vec!["expression-bad".to_owned()])
    );
    assert_eq!(keys(&package("")), Some(vec!["licence-missing".to_owned()]));
    assert_eq!(
        keys(&package("license-file = \"LICENSE\"")),
        Some(vec!["no-expression".to_owned()])
    );
}

#[test]
fn the_workspace_package_and_an_inherited_licence_are_read_from_the_same_file() {
    let workspace = "[workspace.package]\nlicense = \"MIT\"\n";
    assert_eq!(keys(workspace), Some(vec![]));
    assert_eq!(
        keys("[workspace.package]\nlicense = \"ISC\"\n"),
        Some(vec!["licence-unknown".to_owned()])
    );
    let both = format!(
        "{workspace}[package]\nname = \"a\"\nversion = \"0.1.0\"\nlicense.workspace = true\n"
    );
    assert_eq!(keys(&both), Some(vec![]));
    // an inherited licence with nothing to inherit from in this file: the host passes the root manifest, too
    assert_eq!(keys(&package("license.workspace = true")), None);
    // a virtual workspace has no licence of its own
    assert_eq!(keys("[workspace]\nmembers = [\"a\"]\n"), None);
}

#[test]
fn other_files_have_no_opinion_and_unreadable_ones_are_refused() {
    assert!(matches!(
        rule().decide(&SourceFile::new("src/a.rs", "")),
        Outcome::Nothing
    ));
    let broken = rule().decide(&SourceFile::new("Cargo.toml", "[package"));
    assert!(matches!(broken, Outcome::No(ref r) if r.code == "unreadable"));
    let bad_path = rule().decide(&SourceFile::new("../Cargo.toml", ""));
    assert!(matches!(bad_path, Outcome::No(ref r) if r.code == "path-bad"));
    assert_eq!(rule().name(), "licence-policy");
}

#[test]
fn the_cross_test_names_what_differs_between_the_data_and_the_spdx_crate() {
    let all: Vec<&str> = spdx::identifiers::LICENSES.iter().map(|l| l.name).collect();
    assert!(compare_with_spdx_crate(all.iter().copied()).is_equal());
    // one id missing in the data, one the crate does not know
    let mut data: Vec<&str> = all.iter().copied().filter(|id| *id != "MIT").collect();
    data.push("Not-A-Licence-1.0");
    let difference = compare_with_spdx_crate(data);
    assert_eq!(difference.only_in_crate, vec!["MIT".to_owned()]);
    assert_eq!(
        difference.only_in_data,
        vec!["Not-A-Licence-1.0".to_owned()]
    );
    assert!(!difference.is_equal());
}

#[test]
fn both_sections_of_a_manifest_are_judged_and_an_unknown_exception_is_a_finding() {
    let both = "[package]\nname = \"fs-x\"\nversion = \"0.1.0\"\nlicense = \"MIT\"\n[workspace.package]\nlicense = \"GPL-3.0-only\"\n";
    assert_eq!(keys(both), Some(vec!["licence-not-allowed".to_owned()]));
    // a member that inherits is judged once, through the workspace section
    let inherits = "[package]\nname = \"fs-x\"\nversion = \"0.1.0\"\nlicense.workspace = true\n[workspace.package]\nlicense = \"GPL-3.0-only\"\n";
    assert_eq!(keys(inherits), Some(vec!["licence-not-allowed".to_owned()]));
    assert_eq!(
        keys(&package("license = \"MIT WITH Classpath-exception-2.0\"")),
        Some(vec![])
    );
    // a name the strict reader does not know is a bad expression
    assert_eq!(
        keys(&package("license = \"MIT WITH Made-up-exception\"")),
        Some(vec!["expression-bad".to_owned()])
    );
    // an exception the reader knows but the data list does not hold is unknown
    let without = LicencePolicy::new(["MIT"], ["MIT"], []);
    let manifest = package("license = \"MIT WITH Classpath-exception-2.0\"");
    match without.decide(&SourceFile::new("Cargo.toml", &manifest)) {
        Outcome::Yes(list) => {
            let texts: Vec<String> = list.into_iter().map(|f| f.text).collect();
            assert_eq!(texts, ["exception-unknown"]);
        }
        other => panic!("a list: {:?}", other.forget()),
    }
}
