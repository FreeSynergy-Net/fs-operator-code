//! Rows of the rule `door-use`: a counted exception lets exactly its count through, a holder is only its package and its paths, a path that
//! does not resolve is red unless the crate is older than the list says, and the lists that say more than they should are warnings.
//!
//! Pattern: Table of cases – the evidence of a lint run and an exception list in, the findings (place, level, rule, text) out.

use fs_core_operators::{Operator, Outcome};
use fs_operator_code::{DoorEvidence, DoorExceptions, DoorUse, DoorUses};

fn seen(line: u32, package: &str, path: &str) -> DoorUse {
    DoorUse {
        file: "src/a.rs".to_owned(),
        line,
        column: 1,
        path: path.to_owned(),
        package: package.to_owned(),
    }
}

fn run(list: &str, repo: &str, evidence: &DoorEvidence) -> Vec<String> {
    let rule = DoorUses::new(DoorExceptions::parse(list).expect("a list"), repo).expect("a repo");
    match rule.decide(evidence) {
        Outcome::Yes(found) => found
            .iter()
            .map(|f| format!("{} {} {} {}", f.place, f.level.word(), f.rule, f.text))
            .collect(),
        _ => vec!["refused".to_owned()],
    }
}

const ONE: &str = "[[allow]]\nrepo='r'\nfile='src/a.rs'\npath='p::x'\ncount=1\nreason='door'\n";

#[test]
fn a_counted_exception_lets_exactly_its_count_through() {
    let mut evidence = DoorEvidence::default();
    evidence.uses.push(seen(1, "a", "p::x"));
    assert_eq!(run(ONE, "r", &evidence), Vec::<String>::new());
    assert_eq!(
        run(ONE, "other", &evidence),
        ["src/a.rs:1:1 error door-use p::x"]
    );
    evidence.uses.push(seen(2, "a", "p::x"));
    assert_eq!(
        run(ONE, "r", &evidence),
        [
            "src/a.rs:1:1 error door-use p::x",
            "src/a.rs:2:1 error door-use p::x"
        ]
    );
}

#[test]
fn a_holder_is_only_its_package_and_its_paths() {
    let holder = "[[holder]]\nrepo='r'\npackage='a'\npaths=['p::x']\nreason='connection'\n";
    let mut evidence = DoorEvidence::default();
    evidence.uses.push(seen(1, "a", "p::x"));
    assert_eq!(run(holder, "r", &evidence), Vec::<String>::new());
    evidence.uses.push(seen(2, "b", "p::x"));
    evidence.uses.push(seen(3, "a", "p::y"));
    assert_eq!(
        run(holder, "r", &evidence),
        [
            "src/a.rs:2:1 error door-use p::x",
            "src/a.rs:3:1 error door-use p::y"
        ]
    );
}

#[test]
fn unresolved_and_silent_are_red_unless_the_version_is_older() {
    let older = "[[not-yet]]\npath='p::x'\nbelow='1.0.0'\nuntil='PR'\n";
    let mut evidence = DoorEvidence::default();
    evidence.unresolved.push("p::x".to_owned());
    evidence
        .versions
        .insert("p".to_owned(), "0.9.0".parse().expect("version"));
    assert_eq!(
        run("", "r", &evidence),
        ["Cargo.toml:1:1 error door-unresolved p::x"]
    );
    assert_eq!(
        run(older, "r", &evidence),
        ["Cargo.toml:1:1 note door-not-yet p::x"]
    );
    evidence.silent.push("a".to_owned());
    assert_eq!(
        run(older, "r", &evidence),
        [
            "Cargo.toml:1:1 error door-silent a",
            "Cargo.toml:1:1 note door-not-yet p::x"
        ]
    );
    evidence.silent.clear();
    evidence
        .versions
        .insert("p".to_owned(), "1.0.0".parse().expect("version"));
    assert_eq!(
        run(older, "r", &evidence),
        ["Cargo.toml:1:1 error door-unresolved p::x"]
    );
}

#[test]
fn fewer_uses_or_none_are_warnings_and_an_open_site_is_a_note() {
    let open = "[[open]]\nrepo='r'\nfile='src/b.rs'\npath='p::y'\ncount=1\nreason='r'\nremoved-by='the card'\n";
    let mut evidence = DoorEvidence::default();
    assert_eq!(
        run(&format!("{ONE}{open}"), "r", &evidence),
        [
            "src/a.rs:1:1 warning door-stale p::x",
            "src/b.rs:1:1 warning door-stale p::y"
        ]
    );
    evidence.uses.push(DoorUse {
        file: "src/b.rs".to_owned(),
        ..seen(5, "a", "p::y")
    });
    assert_eq!(
        run(&format!("{ONE}{open}"), "r", &evidence),
        [
            "src/b.rs:1:1 note door-open p::y",
            "src/a.rs:1:1 warning door-stale p::x"
        ]
    );
}

#[test]
fn a_list_that_is_not_right_cannot_be_read() {
    for bad in [
        "[[allow]]\nrepo='r'\nfile='f'\npath='p'\ncount=1\n",
        "[[open]]\nrepo='r'\nfile='f'\npath='p'\ncount=1\nreason='x'\n",
        "[[allow]]\nrepo='r'\nfile='f'\npath='p'\ncount=1\nreason='x'\nextra=1\n",
        "[[not-yet]]\npath='p'\nbelow='one'\nuntil='x'\n",
        "[unknown]\n",
    ] {
        assert!(DoorExceptions::parse(bad).is_err(), "{bad}");
    }
    assert!(DoorUses::new(DoorExceptions::default(), " ").is_none());
}
