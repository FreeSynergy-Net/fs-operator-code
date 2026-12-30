//! Rows of the rule `lock-sources`: a library of the list in two versions or from two sources is a finding; one copy, a library not on the list and
//! files that are no lock are clean or without opinion.
//!
//! Pattern: Table of cases – a lock text in, the number of findings out.

use fs_core_operators::{Operator, Outcome};
use fs_operator_code::{LockSources, SourceFile};

fn count(rule: &LockSources, path: &str, text: &str) -> usize {
    match rule.decide(&SourceFile::new(path, text)) {
        Outcome::Yes(list) => list.len(),
        other => panic!("an answer with a list: {:?}", other.forget()),
    }
}

fn package(name: &str, version: &str, source: &str) -> String {
    format!("[[package]]\nname = \"{name}\"\nversion = \"{version}\"\nsource = \"{source}\"\n")
}

const REGISTRY: &str = "registry+https://github.com/FreeSynergy-Net/fs-crates";

#[test]
fn one_copy_is_clean_and_two_copies_are_one_finding_each_library() {
    let rule = LockSources::new(["fs-core-value", "fs-core-code"]);
    assert_eq!(
        count(
            &rule,
            "Cargo.lock",
            &package("fs-core-value", "0.4.0", REGISTRY)
        ),
        0
    );
    let two_versions =
        package("fs-core-value", "0.4.0", REGISTRY) + &package("fs-core-value", "0.3.0", REGISTRY);
    assert_eq!(count(&rule, "Cargo.lock", &two_versions), 1);
    let two_sources = package("fs-core-code", "0.4.0", REGISTRY)
        + &package(
            "fs-core-code",
            "0.4.0",
            "git+https://github.com/FreeSynergy-Net/fs-core-registry?rev=abc#abc",
        );
    assert_eq!(count(&rule, "sub/Cargo.lock", &two_sources), 1);
    let both = two_versions + &two_sources;
    assert_eq!(count(&rule, "Cargo.lock", &both), 2);
}

#[test]
fn a_library_off_the_list_is_not_judged_and_other_files_have_no_opinion() {
    let rule = LockSources::new(["fs-core-value"]);
    let twice = package("serde", "1.0.0", REGISTRY) + &package("serde", "1.0.1", REGISTRY);
    assert_eq!(count(&rule, "Cargo.lock", &twice), 0);
    assert!(matches!(
        rule.decide(&SourceFile::new("Cargo.toml", &twice)),
        Outcome::Nothing
    ));
    assert!(matches!(
        LockSources::new([]).decide(&SourceFile::new("Cargo.lock", &twice)),
        Outcome::Nothing
    ));
    assert_eq!(count(&rule, "Cargo.lock", "= not toml"), 1);
}
