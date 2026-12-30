//! Rows of the rule `blinc-lock`: the approved mirror tag passes; crates.io, path, other tags or shas, forks, two sources, an expired approval and an
//! unreadable lock are findings; a lock without Blinc is clean; any file but the root lock has no opinion.
//!
//! Pattern: Table of cases – a lock text in, the finding keys out.

use fs_core_operators::{Operator, Outcome};
use fs_operator_code::{BlincApproval, BlincLock, SourceFile};

const SHA: &str = "d47854e69a55a0ebba7663dae29012a3511d28be";
const OTHER: &str = "cf925af1230dafdb06598d8c33c4b1c9f00b13a9";

fn rule(today: &str, extra_lines: &str) -> BlincLock {
    let text =
        format!("fs-blinc-3.3 {SHA}\nfs-blinc-3.1 {OTHER} # expires 2026-12-31\n{extra_lines}");
    BlincLock::new(BlincApproval::parse(&text, today).expect("an approval"))
}

fn keys(rule: &BlincLock, path: &str, text: &str) -> Vec<String> {
    match rule.decide(&SourceFile::new(path, text)) {
        Outcome::Yes(list) => list.into_iter().map(|finding| finding.text).collect(),
        other => panic!("an answer with a list: {:?}", other.forget()),
    }
}

fn package(name: &str, version: &str, source: &str) -> String {
    format!("[[package]]\nname = \"{name}\"\nversion = \"{version}\"\nsource = \"{source}\"\n")
}

fn mirror(tag: &str, sha: &str) -> String {
    format!("git+https://github.com/FreeSynergy-Net/Blinc?tag={tag}#{sha}")
}

#[test]
fn the_approved_tag_with_its_sha_is_clean_and_a_lock_without_blinc_too() {
    let rule = rule("2026-12-30", "");
    let lock = package("blinc-core", "0.1.0", &mirror("fs-blinc-3.3", SHA));
    assert_eq!(keys(&rule, "Cargo.lock", &lock), Vec::<String>::new());
    let plain = package(
        "serde",
        "1.0.0",
        "registry+https://github.com/rust-lang/crates.io-index",
    );
    assert_eq!(keys(&rule, "Cargo.lock", &plain), Vec::<String>::new());
}

#[test]
fn every_other_source_is_a_finding() {
    let rule = rule("2026-12-30", "");
    for source in [
        mirror("fs-blinc-3.3", OTHER),
        mirror("fs-blinc-9.9", SHA),
        "registry+https://github.com/rust-lang/crates.io-index".to_owned(),
        "git+https://github.com/someone/blinc-app-fix?tag=fs-blinc-3.3#d47854e69a55a0ebba7663dae29012a3511d28be".to_owned(),
        format!("git+https://github.com/FreeSynergy-Net/Blinc?rev={SHA}#{SHA}"),
    ] {
        let lock = package("blinc-core", "0.1.0", &source);
        assert_eq!(keys(&rule, "Cargo.lock", &lock), ["source-not-approved"], "{source}");
    }
    let path_only = "[[package]]\nname = \"blinc-core\"\nversion = \"0.1.0\"\n";
    assert_eq!(
        keys(&rule, "Cargo.lock", path_only),
        ["source-not-approved"]
    );
}

#[test]
fn two_approved_sources_in_one_lock_are_one_more_finding() {
    let rule = rule("2026-12-30", "");
    let lock = package("blinc-a", "0.1.0", &mirror("fs-blinc-3.3", SHA))
        + &package("blinc-b", "0.1.0", &mirror("fs-blinc-3.1", OTHER));
    assert_eq!(keys(&rule, "Cargo.lock", &lock), ["two-sources"]);
}

#[test]
fn an_expired_approval_is_a_finding_and_approves_nothing() {
    let rule = rule("2027-01-01", "");
    let lock = package("blinc-core", "0.1.0", &mirror("fs-blinc-3.1", OTHER));
    assert_eq!(
        keys(&rule, "Cargo.lock", &lock),
        ["approval-expired", "source-not-approved"]
    );
}

#[test]
fn the_extra_crates_need_their_own_tag_with_the_version_of_the_lock() {
    let line = format!("extra blinc_noise fs-blinc_noise-0.1.0-1 {SHA} # base {OTHER}\n");
    let rule = rule("2026-12-30", &line);
    let good = "git+https://github.com/FreeSynergy-Net/blinc_noise?tag=fs-blinc_noise-0.1.0-1#"
        .to_owned()
        + SHA;
    assert_eq!(
        keys(&rule, "Cargo.lock", &package("blinc_noise", "0.1.0", &good)),
        Vec::<String>::new()
    );
    assert_eq!(
        keys(&rule, "Cargo.lock", &package("blinc_noise", "0.2.0", &good)),
        ["source-not-approved"]
    );
}

#[test]
fn only_the_root_lock_is_read_and_a_broken_lock_is_a_finding() {
    let rule = rule("2026-12-30", "");
    let bad = package("blinc-core", "0.1.0", "x");
    assert!(matches!(
        rule.decide(&SourceFile::new("sub/Cargo.lock", &bad)),
        Outcome::Nothing
    ));
    assert!(matches!(
        rule.decide(&SourceFile::new("Cargo.toml", &bad)),
        Outcome::Nothing
    ));
    assert_eq!(
        keys(&rule, "Cargo.lock", "this is = = not toml"),
        ["lock-not-toml"]
    );
}

#[test]
fn the_approved_file_is_read_strictly() {
    for bad in [
        "",
        "fs-blinc-3.3 abc",
        "tag-x d47854e69a55a0ebba7663dae29012a3511d28be",
        "extra other fs-other-1.0.0-1 d47854e69a55a0ebba7663dae29012a3511d28be # base d47854e69a55a0ebba7663dae29012a3511d28be",
    ] {
        assert!(BlincApproval::parse(bad, "2026-12-30").is_err(), "{bad}");
    }
    assert!(
        BlincApproval::parse(
            &format!("fs-blinc-3.3 {SHA}\nfs-blinc-3.3 {SHA}"),
            "2026-12-30"
        )
        .is_err()
    );
    assert!(BlincApproval::parse(&format!("fs-blinc-3.3 {SHA}"), "30.12.2026").is_err());
}
