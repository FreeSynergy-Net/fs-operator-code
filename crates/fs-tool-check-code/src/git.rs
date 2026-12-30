//! Reading the commits of a range from git: the one place of the host that starts a process.
//!
//! Pattern: Host adapter – `git log` in, a `CommitList` out; any failure is an error, never an empty list (an unreadable history is not a
//! clean history).

use std::path::Path;
use std::process::Command;

use fs_operator_code::CommitList;

/// The commits of `base..HEAD` in the checkout `root`. `base` must not start with `-` (it would be read as an option).
///
/// # Errors
/// When git cannot be started, ends with a failure code, or prints a line of another shape.
pub fn read_commits(root: &Path, base: &str) -> Result<CommitList, String> {
    if base.is_empty() || base.starts_with('-') {
        return Err(format!("the base `{base}` is not a revision name"));
    }
    let output = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(["log", "--format=%H %ae %ce"])
        .arg(format!("{base}..HEAD"))
        .arg("--")
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .output()
        .map_err(|why| format!("git could not be started: {why}"))?;
    if !output.status.success() {
        return Err(format!(
            "git log {base}..HEAD failed: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    CommitList::parse(&String::from_utf8_lossy(&output.stdout)).ok_or_else(|| {
        "git log printed a line that is not `<hash> <author> <committer>`".to_owned()
    })
}
