//! Rows of the frozen folders in the host: a folder with a valid lock is not asked for a `Pattern:` line, a changed folder or a lock for
//! another name is, and no other rule is skipped.
//!
//! Pattern: Fixture folder – a checkout written under the target folder of the test run, never under `/tmp`.

use std::fs;
use std::path::{Path, PathBuf};

use fs_operator_code::folder_hash;
use fs_tool_check_code::{Settings, check_files, read_checkout, read_frozen};

const FILE: &str = "//! A frozen module.\nfn a() {}\n";

fn checkout(name: &str, lock_name: &str, hash: Option<&str>) -> PathBuf {
    let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = fs::remove_dir_all(&root);
    let folder = root.join("crates/x/src/v1");
    fs::create_dir_all(&folder).expect("a folder");
    fs::write(folder.join("a.rs"), FILE).expect("a file");
    let listing = vec![("a.rs".to_owned(), FILE.as_bytes().to_vec())];
    let hash = hash.map_or_else(|| folder_hash(&listing), str::to_owned);
    fs::create_dir_all(root.join("locks")).expect("locks");
    fs::write(
        root.join(format!("locks/{lock_name}.sha256")),
        format!("folder: crates/x/src/v1\nsha256: {hash}\n"),
    )
    .expect("a lock");
    fs::write(root.join("crates/x/src/lib.rs"), "//! Root.\n").expect("a root");
    root
}

fn report(root: &Path) -> String {
    let settings = Settings {
        frozen: read_frozen(root),
        ..Settings::default()
    };
    let read = read_checkout(root, false).expect("a checkout");
    check_files(&read.files, &settings, read.left_out).text()
}

#[test]
fn a_valid_lock_skips_only_the_pattern_line() {
    let text = report(&checkout("frozen-ok", "v1", None));
    assert!(!text.contains("pattern-line"), "{text}");
}

#[test]
fn a_changed_folder_a_wrong_name_or_a_wrong_hash_asks_for_the_pattern_again() {
    for (name, lock, hash) in [
        ("frozen-name", "other", None),
        ("frozen-hash", "v1", Some("0".repeat(64))),
    ] {
        let text = report(&checkout(name, lock, hash.as_deref()));
        assert!(
            text.contains("crates/x/src/v1/a.rs:1:1 error pattern-line"),
            "{text}"
        );
    }
    let root = checkout("frozen-changed", "v1", None);
    fs::write(root.join("crates/x/src/v1/extra.txt"), "x").expect("a change");
    let text = report(&root);
    assert!(text.contains("pattern-line"), "{text}");
}

#[test]
fn a_frozen_folder_is_still_checked_by_the_other_rules() {
    let root = checkout("frozen-other", "v1", None);
    let long = "fn a() {}\n".repeat(310);
    let folder = root.join("crates/x/src/v1");
    fs::write(folder.join("big.rs"), format!("//! Big.\n{long}")).expect("a big file");
    let mut lock = fs::read_to_string(root.join("locks/v1.sha256")).expect("lock");
    let files = vec![
        ("a.rs".to_owned(), FILE.as_bytes().to_vec()),
        (
            "big.rs".to_owned(),
            format!("//! Big.\n{long}").into_bytes(),
        ),
    ];
    lock = lock.replace(
        lock.lines().nth(1).expect("hash line"),
        &format!("sha256: {}", folder_hash(&files)),
    );
    fs::write(root.join("locks/v1.sha256"), lock).expect("lock");
    let text = report(&root);
    assert!(!text.contains("pattern-line"), "{text}");
    assert!(text.contains("file-length"), "{text}");
}

#[cfg(unix)]
#[test]
fn a_link_inside_a_frozen_folder_unfreezes_it() {
    let root = checkout("frozen-link", "v1", None);
    std::os::unix::fs::symlink("a.rs", root.join("crates/x/src/v1/link.rs")).expect("a link");
    let text = report(&root);
    assert!(text.contains("pattern-line"), "{text}");
}

#[test]
fn a_lock_that_is_not_understood_is_a_refusal_in_the_report() {
    let root = checkout("frozen-refused", "v1", None);
    fs::write(
        root.join("locks/old.sha256"),
        "ordner: crates/x/src/v1\nsha256: x\n",
    )
    .expect("a lock");
    let text = report(&root);
    assert!(
        text.contains("locks/old.sha256 refused frozen-folder line-unknown"),
        "{text}"
    );
    // the valid lock beside it still freezes its folder
    assert!(!text.contains("v1/a.rs:1:1 error pattern-line"), "{text}");
}
