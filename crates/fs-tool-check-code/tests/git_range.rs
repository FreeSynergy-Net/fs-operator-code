//! Rows of the history reader: the commits of `base..HEAD` of a small repository made under the target folder, judged by `commit-identity`;
//! an unknown base and a base that looks like an option are errors, never an empty list.
//!
//! Pattern: Fixture repository – built with the git of the machine under the target folder of the test run, never under `/tmp`.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use fs_core_operators::{Operator, Outcome};
use fs_operator_code::CommitIdentity;
use fs_tool_check_code::read_commits;

fn git(root: &Path, who: &str, args: &[&str]) {
    let status = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(["-c", &format!("user.email={who}"), "-c", "user.name=T"])
        .args(args)
        .env("GIT_COMMITTER_EMAIL", who)
        .env("GIT_AUTHOR_EMAIL", who)
        .status()
        .expect("git starts");
    assert!(status.success(), "git {args:?}");
}

fn repository(name: &str) -> PathBuf {
    let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).expect("a folder");
    git(&root, "a@b.c", &["init", "-q", "-b", "main"]);
    git(
        &root,
        "a@b.c",
        &["commit", "-q", "--allow-empty", "-m", "base"],
    );
    git(&root, "a@b.c", &["tag", "base"]);
    fs::write(root.join("f"), "x").expect("a file");
    git(&root, "a@b.c", &["add", "f"]);
    git(
        &root,
        "other@example.org",
        &["commit", "-q", "-m", "second"],
    );
    root
}

#[test]
fn the_range_is_read_and_judged() {
    let root = repository("git-range");
    let commits = read_commits(&root, "base").expect("the range");
    assert_eq!(commits.lines().len(), 1);
    let rule = CommitIdentity::new("a@b.c").expect("an address");
    match rule.decide(&commits) {
        Outcome::Yes(found) => {
            let texts: Vec<_> = found.iter().map(|finding| finding.text.as_str()).collect();
            assert_eq!(
                texts,
                ["author-address-differs", "committer-address-differs"]
            );
        }
        other => panic!("an answer with a list: {:?}", other.forget()),
    }
}

#[test]
fn an_unknown_base_or_an_option_is_an_error() {
    let root = repository("git-range-bad");
    assert!(read_commits(&root, "no-such-revision").is_err());
    assert!(read_commits(&root, "--all").is_err());
    assert!(read_commits(&root, "").is_err());
}
