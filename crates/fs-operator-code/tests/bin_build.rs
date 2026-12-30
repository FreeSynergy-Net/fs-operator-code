//! Rows of the check `bin-build`: a clean build gives an empty list, an error gives a finding at its place with its code, a failed build
//! that names no place is placed at the manifest, a failed run with no error line is a refusal, and a path outside the checkout is a refusal.
//!
//! Pattern: Table of cases – the captured output of `cargo build --message-format=short` in, the findings out.

use fs_core_operators::{Operator, Outcome};
use fs_operator_code::{BinBuild, CommandReport};

fn run(succeeded: bool, stdout: &str, stderr: &str) -> Result<Vec<String>, String> {
    run_in("/work/repo", succeeded, stdout, stderr)
}

fn run_in(root: &str, succeeded: bool, stdout: &str, stderr: &str) -> Result<Vec<String>, String> {
    match BinBuild.decide(&CommandReport::new(root, succeeded, stdout, stderr)) {
        Outcome::Yes(list) => Ok(list
            .iter()
            .map(|f| format!("{} {} {} {}", f.place, f.level.word(), f.rule, f.text))
            .collect()),
        Outcome::No(why) => Err(why.code),
        _ => Err("other".to_owned()),
    }
}

#[test]
fn an_error_line_gives_a_finding_at_its_place_with_its_code() {
    let err = "   Compiling a v0.1.0\n/work/repo/src/main.rs:4:9: error[E0432]: unresolved import `x`\ncrates/b/src/lib.rs:2:1: error: expected item\nsrc/c.rs:1:1: warning: unused\nerror: could not compile `a`\n";
    assert_eq!(
        run(false, "", err),
        Ok(vec![
            "src/main.rs:4:9 error bin-build-error E0432".to_owned(),
            "crates/b/src/lib.rs:2:1 error bin-build-error compiler".to_owned(),
        ])
    );
}

#[test]
fn a_failed_build_without_a_place_sits_at_the_manifest() {
    assert_eq!(
        run(false, "", "error: failed to select a version for `x`\n"),
        Ok(vec![
            "Cargo.toml:1:1 error bin-build-error compiler".to_owned()
        ])
    );
}

#[test]
fn clean_failed_silent_and_outside_runs() {
    assert_eq!(run(true, "", "   Compiling a v0.1.0\n"), Ok(vec![]));
    assert_eq!(run(false, "", "killed"), Err("tool-failed".to_owned()));
    assert_eq!(
        run(false, "", "/other/src/x.rs:1:1: error[E0001]: x\n"),
        Err("path-outside".to_owned())
    );
    assert_eq!(BinBuild.name(), "bin-build");
}

#[test]
fn a_windows_path_is_read_below_a_windows_root_and_refused_outside_it() {
    let err = "C:\\work\\repo\\src\\main.rs:4:9: error[E0432]: unresolved import `x`\n";
    assert_eq!(
        run_in("C:\\work\\repo", false, "", err),
        Ok(vec![
            "src/main.rs:4:9 error bin-build-error E0432".to_owned()
        ])
    );
    assert_eq!(
        run_in("D:\\other", false, "", err),
        Err("path-outside".to_owned())
    );
}
