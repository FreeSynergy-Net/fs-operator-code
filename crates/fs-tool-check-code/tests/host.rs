//! Rows of the host: a small checkout on disk is read (skipping `target` and `.git`), the rules run, the report says what it found, names the
//! rules that did not run and is not clean while any of that stands.
//!
//! Pattern: Fixture folder – a checkout written under the target folder of the test run, never under `/tmp`.

use std::fs;
use std::path::PathBuf;

use fs_tool_check_code::{Identity, Licences, Settings, check_files, read_checkout};

fn checkout(name: &str) -> PathBuf {
    let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = fs::remove_dir_all(&root);
    for (path, text) in [
        ("src/lib.rs", "pub fn broken() {}\n"),
        ("src/ok.rs", "//! Pattern: x.\nfn a() {}\n"),
        ("target/hidden.rs", "fn x() {}\n"),
        (".git/config.rs", "fn y() {}\n"),
        (
            "Cargo.toml",
            "[package]\nname = \"fs-x\"\nversion = \"0.1.0\"\nlicense = \"GPL-3.0-only\"\n",
        ),
        ("README.md", "text\n"),
    ] {
        let file = root.join(path);
        fs::create_dir_all(file.parent().expect("a parent")).expect("a folder");
        fs::write(file, text).expect("a file");
    }
    root
}

#[test]
fn the_walk_reads_sources_and_manifests_and_skips_target_and_git() {
    let root = checkout("host-walk");
    let read = read_checkout(&root, false).expect("a checkout");
    let paths: Vec<&str> = read
        .files
        .iter()
        .map(fs_operator_code::SourceFile::path)
        .collect();
    assert_eq!(paths, ["Cargo.toml", "src/lib.rs", "src/ok.rs"]);
    let all = read_checkout(&root, true).expect("a program checkout");
    assert_eq!(all.files.len(), 4);
}

#[test]
fn the_report_names_findings_and_the_rules_that_did_not_run() {
    let root = checkout("host-report");
    let read = read_checkout(&root, false).expect("a checkout");
    let report = check_files(&read.files, &Settings::default(), read.left_out);
    let text = report.text();
    assert!(text.contains("src/lib.rs:1:1 error module-doc"), "{text}");
    assert!(
        text.contains("logic-in-lib") || text.contains("no-logic-in-lib"),
        "{text}"
    );
    assert!(text.contains("NOT RUN licence-policy"), "{text}");
    assert!(!report.is_clean());
}

#[test]
fn a_licence_that_is_not_allowed_is_a_finding_when_the_lists_are_given() {
    let root = checkout("host-licence");
    let read = read_checkout(&root, false).expect("a checkout");
    let settings = Settings {
        licences: Some(Licences {
            known: vec!["MIT".into(), "GPL-3.0-only".into()],
            allowed: vec!["MIT".into()],
            exceptions: vec![],
        }),
        ..Settings::default()
    };
    let text = check_files(&read.files, &settings, 0).text();
    assert!(
        text.contains("Cargo.toml:1:1 error licence-policy licence-not-allowed"),
        "{text}"
    );
    assert!(!text.contains("NOT RUN licence-policy"), "{text}");
}

#[test]
fn a_file_left_out_makes_the_report_not_clean() {
    let root = checkout("host-left-out");
    // a Rust source over the bound would pass every rule unread
    fs::write(
        root.join("src/big.rs"),
        "x".repeat(usize::try_from(fs_tool_check_code::MAX_FILE_BYTES).expect("a size") + 1),
    )
    .expect("a big file");
    let read = read_checkout(&root, false).expect("a checkout");
    assert_eq!(read.left_out, 1);
    let ok_only = vec![fs_operator_code::SourceFile::new(
        "src/ok.rs",
        "//! Pattern: x.\nfn a() {}\n",
    )];
    let settings = Settings {
        licences: Some(Licences {
            known: vec![],
            allowed: vec![],
            exceptions: vec![],
        }),
        floor: Some(vec![]),
        german_words: Some(vec![]),
        blinc: Some(
            fs_operator_code::BlincApproval::parse(
                "fs-blinc-3.3 d47854e69a55a0ebba7663dae29012a3511d28be",
                "2026-12-30",
            )
            .expect("an approval"),
        ),
        identity: Some(Identity {
            address: "support@freesynergy.net".into(),
            commits: fs_operator_code::CommitList::parse("").expect("an empty list"),
        }),
        ..Settings::default()
    };
    // everything else clean, so only the left-out file decides
    assert!(check_files(&ok_only, &settings, 0).is_clean());
    let report = check_files(&ok_only, &settings, read.left_out);
    assert!(!report.is_clean());
    assert!(report.text().contains("left out 1 files"));
}
