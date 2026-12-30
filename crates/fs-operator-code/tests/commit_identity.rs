//! Rows of the rule `commit-identity`: author and committer are judged apart, names are not judged, a list that cannot be read is no list.
//!
//! Pattern: Table of cases – a commit list in, the finding texts out.

use fs_core_operators::{Operator, Outcome};
use fs_operator_code::{CommitIdentity, CommitList};

const A: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const B: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";

fn texts(log: &str) -> Vec<String> {
    let rule = CommitIdentity::new("support@freesynergy.net").expect("an address");
    let list = CommitList::parse(log).expect("a readable list");
    match rule.decide(&list) {
        Outcome::Yes(found) => found.into_iter().map(|finding| finding.text).collect(),
        other => panic!("an answer with a list: {:?}", other.forget()),
    }
}

#[test]
fn the_allowed_address_on_both_sides_is_clean() {
    let clean = format!("{A} support@freesynergy.net SUPPORT@freesynergy.net\n");
    assert_eq!(texts(&clean), Vec::<String>::new());
    assert_eq!(texts(""), Vec::<String>::new());
}

#[test]
fn author_and_committer_are_judged_apart() {
    let log = format!(
        "{A} other@example.org support@freesynergy.net\n{B} support@freesynergy.net other@example.org\n"
    );
    assert_eq!(
        texts(&log),
        ["author-address-differs", "committer-address-differs"]
    );
    let both = format!("{A} x@y.z x@y.z\n");
    assert_eq!(texts(&both).len(), 2);
}

#[test]
fn a_line_of_another_shape_is_no_list() {
    assert!(CommitList::parse("abc support@freesynergy.net support@freesynergy.net").is_none());
    assert!(CommitList::parse(&format!("{A} only-two")).is_none());
    assert!(CommitList::parse(&format!("{A} a b c")).is_none());
}

#[test]
fn no_address_no_rule() {
    assert!(CommitIdentity::new("  ").is_none());
}
