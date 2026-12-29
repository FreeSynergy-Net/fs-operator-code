//! Rows of the three checks over a tool run: a clean run gives an empty list, a run with output gives its findings at the right place, a
//! failed run without a finding is a refusal (never clean), and a path outside the checkout is a refusal.
//!
//! Pattern: Table of cases – the captured output of a tool in, the findings (place, level, rule, message key) out.

use fs_core_operators::{Check, Operator, Outcome};
use fs_object_finding::Finding;
use fs_operator_code::{ClippyLints, CommandReport, FormatDiff, TestFailures};

const ROOT: &str = "/work/repo";

fn run<C: Check<Finding, Input = CommandReport>>(
    check: &C,
    succeeded: bool,
    stdout: &str,
    stderr: &str,
) -> Result<Vec<String>, String> {
    match check.decide(&CommandReport::new(ROOT, succeeded, stdout, stderr)) {
        Outcome::Yes(list) => Ok(list
            .iter()
            .map(|f| format!("{} {} {} {}", f.place, f.level.word(), f.rule, f.text))
            .collect()),
        Outcome::No(why) => Err(why.code),
        Outcome::Nothing => Err("nothing".to_owned()),
        Outcome::NotYet(_) => Err("not-yet".to_owned()),
    }
}

#[test]
fn format_diff_names_the_first_differing_line_of_each_block() {
    let out = "Diff in /work/repo/crates/a/src/lib.rs:12:\n-old\n+new\nDiff in /work/repo/src/b.rs:3:\n context\n";
    assert_eq!(
        run(&FormatDiff, false, out, ""),
        Ok(vec![
            "crates/a/src/lib.rs:12:1 error format-diff format-differs".to_owned(),
            "src/b.rs:3:1 error format-diff format-differs".to_owned(),
        ])
    );
    assert_eq!(run(&FormatDiff, true, "", ""), Ok(vec![]));
}

#[test]
fn a_failed_format_run_without_a_block_and_a_path_outside_the_checkout_are_refusals() {
    assert_eq!(
        run(&FormatDiff, false, "", "error: expected item"),
        Err("tool-failed".to_owned())
    );
    assert_eq!(
        run(&FormatDiff, false, "Diff in /elsewhere/x.rs:1:\n", ""),
        Err("path-outside".to_owned())
    );
}

#[test]
fn a_path_with_a_parent_segment_is_never_a_place_of_the_checkout() {
    for bad in [
        "../x.rs",
        "/work/repo/../../etc/x.rs",
        "a/../../b.rs",
        "src/../x.rs",
    ] {
        assert_eq!(
            run(&FormatDiff, false, &format!("Diff in {bad}:1:\n"), ""),
            Err("path-outside".to_owned()),
            "{bad}"
        );
    }
}

fn message(level: &str, code: Option<&str>, file: &str, line: u32, primary: bool) -> String {
    let code = code.map_or("null".to_owned(), |c| format!("{{\"code\":\"{c}\"}}"));
    format!(
        "{{\"reason\":\"compiler-message\",\"message\":{{\"level\":\"{level}\",\"code\":{code},\"spans\":[{{\"file_name\":\"{file}\",\"line_start\":{line},\"column_start\":5,\"is_primary\":{primary}}}]}}}}\n"
    )
}

#[test]
fn clippy_lints_gives_one_finding_per_primary_place_and_ignores_the_rest() {
    let mut out = String::new();
    out += &message(
        "warning",
        Some("clippy::needless_return"),
        "src/a.rs",
        7,
        true,
    );
    out += &message("error", Some("E0308"), "/work/repo/src/b.rs", 2, true);
    out += &message("note", None, "src/a.rs", 1, true);
    out += &message("warning", Some("clippy::x"), "src/a.rs", 9, false);
    out += "{\"reason\":\"compiler-artifact\"}\nnot json\n";
    assert_eq!(
        run(&ClippyLints, false, &out, ""),
        Ok(vec![
            "src/a.rs:7:5 warning clippy-lint clippy::needless_return".to_owned(),
            "src/b.rs:2:5 error clippy-lint E0308".to_owned(),
        ])
    );
    assert_eq!(run(&ClippyLints, true, "", ""), Ok(vec![]));
    assert_eq!(
        run(&ClippyLints, false, "", "error: could not compile"),
        Err("tool-failed".to_owned())
    );
}

#[test]
fn test_failures_gives_a_finding_at_the_panic_place_or_at_the_manifest() {
    let panic = "thread 'a::b' (12) panicked at crates/x/tests/t.rs:99:21:\nboom\n";
    assert_eq!(
        run(&TestFailures, false, "", panic),
        Ok(vec![
            "crates/x/tests/t.rs:99:1 error test-failure test-failed".to_owned()
        ])
    );
    let absolute = "thread 'q' panicked at /work/repo/src/lib.rs:4:9:\nboom\n";
    assert_eq!(
        run(&TestFailures, false, "", absolute),
        Ok(vec![
            "src/lib.rs:4:1 error test-failure test-failed".to_owned()
        ])
    );
    // a failed test that names no place
    assert_eq!(
        run(&TestFailures, false, "test a::b ... FAILED\n", ""),
        Ok(vec![
            "Cargo.toml:1:1 error test-failure test-failed".to_owned()
        ])
    );
    assert_eq!(
        run(&TestFailures, false, "        FAIL [ 0.1s] c t\n", ""),
        Ok(vec![
            "Cargo.toml:1:1 error test-failure test-failed".to_owned()
        ])
    );
    assert_eq!(run(&TestFailures, true, "test a ... ok\n", ""), Ok(vec![]));
    assert_eq!(
        run(&TestFailures, false, "", "killed"),
        Err("tool-failed".to_owned())
    );
}

#[test]
fn every_check_names_itself_by_its_registry_key() {
    assert_eq!(FormatDiff.name(), "format-diff");
    assert_eq!(ClippyLints.name(), "clippy-lints");
    assert_eq!(TestFailures.name(), "test-failures");
}
