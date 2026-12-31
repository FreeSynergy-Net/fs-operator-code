//! Rows of the frozen folders: the folder hash is the one of `tools/hash-folder.sh`, a lock counts only with the right name, path and hash,
//! and only a file below a frozen folder is covered.
//!
//! Pattern: Table of cases – a lock text and a folder listing in, the covered paths out.

use fs_operator_code::{FrozenFolders, FrozenLock, folder_hash};

fn listing() -> Vec<(String, Vec<u8>)> {
    vec![
        ("sub/b.rs".to_owned(), b"bb".to_vec()),
        ("a.txt".to_owned(), b"a\n".to_vec()),
    ]
}

// the value of the shell tool and the python checker for the same two files (a.txt "a\n", sub/b.rs "bb")
const HASH: &str = "c83abc0721ddd136c341325af68309a41ffb4264f18a05ec52e0f949530d22ec";

#[test]
fn the_folder_hash_is_the_one_of_the_shell_tool_whatever_the_order() {
    assert_eq!(folder_hash(&listing()), HASH);
    let mut turned = listing();
    turned.reverse();
    assert_eq!(folder_hash(&turned), HASH);
    let mut changed = listing();
    changed[1].1 = b"a".to_vec();
    assert_ne!(folder_hash(&changed), HASH);
}

#[test]
fn a_lock_needs_its_name_and_a_folder_inside_the_repo() {
    let text = format!("# frozen\n\nfolder: crates/x/src/groups_v1\nsha256: {HASH}\n");
    let lock = FrozenLock::parse("groups_v1", &text).expect("a valid lock");
    assert_eq!(lock.folder, "crates/x/src/groups_v1");
    assert_eq!(lock.sha256, HASH);
    assert_eq!(FrozenLock::parse("other", &text), Err("name-mismatch"));
    for bad in ["../x/groups_v1", "/abs/groups_v1", "a//groups_v1"] {
        let text = format!("folder: {bad}\nsha256: {HASH}\n");
        assert_eq!(
            FrozenLock::parse("groups_v1", &text),
            Err("folder-bad"),
            "{bad}"
        );
    }
    assert_eq!(
        FrozenLock::parse("groups_v1", &format!("sha256: {HASH}\n")),
        Err("folder-missing")
    );
    assert_eq!(
        FrozenLock::parse("groups_v1", "folder: a/groups_v1\n"),
        Err("hash-missing")
    );
}

#[test]
fn a_line_that_is_not_understood_and_a_bad_hash_are_refusals_never_a_silent_nothing() {
    let old = format!("ordner: src/v1\nsha256: {HASH}\n");
    assert_eq!(FrozenLock::parse("v1", &old), Err("line-unknown"));
    let comment = format!("folder: src/v1\nsha256: {HASH}\nfree text is no comment\n");
    assert_eq!(FrozenLock::parse("v1", &comment), Err("line-unknown"));
    for bad in [HASH.to_uppercase(), "abc".to_owned(), String::new()] {
        let text = format!("folder: src/v1\nsha256: {bad}\n");
        assert_eq!(FrozenLock::parse("v1", &text), Err("hash-bad"), "{bad}");
    }
}

#[test]
fn only_a_folder_with_a_matching_hash_covers_its_files() {
    let lock = FrozenLock::parse("v1", &format!("folder: src/v1\nsha256: {HASH}\n")).unwrap();
    let frozen = FrozenFolders::verified(std::slice::from_ref(&lock), |_| Some(HASH.to_owned()));
    assert!(frozen.covers("src/v1/a.rs"));
    assert!(frozen.covers("src/v1/deep/b.rs"));
    assert!(!frozen.covers("src/v10/a.rs"));
    assert!(!frozen.covers("src/v1"));
    let changed = FrozenFolders::verified(std::slice::from_ref(&lock), |_| Some("0".repeat(64)));
    assert!(!changed.covers("src/v1/a.rs"));
    let missing = FrozenFolders::verified(&[lock], |_| None);
    assert!(!missing.covers("src/v1/a.rs"));
}
