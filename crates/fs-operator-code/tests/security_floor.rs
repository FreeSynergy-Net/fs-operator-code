//! Rows of the rule `security-floor` and of the floor reader: a lock or a manifest below the floor gives one finding per entry, a version at
//! or above it none, other files no opinion, unreadable input a refusal, and a bad floor file a sentence.
//!
//! Pattern: Table of cases – a floor file, a file in, the number of findings out.

use fs_core_operators::{Operator, Outcome};
use fs_operator_code::{SecurityFloor, SourceFile, parse_floor};

const FLOOR: &str = r#"
changed_by = "a row"

[[floor]]
crate = "fs-core-x"
first_good = "0.11.0"
reason = "a flaw"
advisory = "fs-core-x 0.11.0: fixed"
"#;

fn rule() -> SecurityFloor {
    SecurityFloor::new(parse_floor(FLOOR).expect("a floor"))
}

fn count(path: &str, text: &str) -> usize {
    match rule().decide(&SourceFile::new(path, text)) {
        Outcome::Yes(list) => list.len(),
        other => panic!("a list: {:?}", other.forget()),
    }
}

fn lock(version: &str) -> String {
    format!(
        "[[package]]\nname = \"fs-core-x\"\nversion = \"{version}\"\n\n[[package]]\nname = \"other\"\nversion = \"0.1.0\"\n"
    )
}

#[test]
fn a_lock_below_the_floor_is_a_finding_and_at_or_above_it_is_clean() {
    assert_eq!(count("Cargo.lock", &lock("0.9.2")), 1);
    assert_eq!(count("Cargo.lock", &lock("0.10.9")), 1);
    assert_eq!(count("Cargo.lock", &lock("0.11.0")), 0);
    assert_eq!(count("Cargo.lock", &lock("1.0.0")), 0);
    let two = format!("{}{}", lock("0.9.0"), lock("0.10.0"));
    assert_eq!(count("sub/Cargo.lock", &two), 2, "an older line counts too");
}

#[test]
fn a_manifest_is_judged_by_the_lowest_version_its_requirement_admits() {
    let m = |spec: &str| format!("[dependencies]\nfs-core-x = {spec}\n");
    assert_eq!(count("Cargo.toml", &m("\"0.9\"")), 1);
    assert_eq!(count("Cargo.toml", &m("\"0.11\"")), 0);
    assert_eq!(
        count(
            "Cargo.toml",
            &m("{ version = \"0.10.1\", registry = \"r\" }")
        ),
        1
    );
    assert_eq!(count("Cargo.toml", &m("{ version = \">=0.11, <2\" }")), 0);
    assert_eq!(
        count("Cargo.toml", &m("{ path = \"../x\" }")),
        0,
        "no version: judged by nothing"
    );
    let tables = "[dev-dependencies]\nfs-core-x = \"0.1\"\n[target.'cfg(unix)'.build-dependencies]\nfs-core-x = \"0.2\"\n[workspace.dependencies]\nfs-core-x = \"0.3\"\n";
    assert_eq!(count("Cargo.toml", tables), 3);
    // cargo treats - and _ alike
    assert_eq!(
        count("Cargo.toml", "[dependencies]\nfs_core_x = \"0.2\"\n"),
        1
    );
    let renamed = "[dependencies]\nalias = { package = \"fs-core-x\", version = \"0.5\" }\n";
    assert_eq!(count("Cargo.toml", renamed), 1);
}

#[test]
fn other_files_have_no_opinion_and_unreadable_input_is_refused() {
    assert!(matches!(
        rule().decide(&SourceFile::new("src/a.rs", "")),
        Outcome::Nothing
    ));
    let broken = rule().decide(&SourceFile::new("Cargo.lock", "[[package"));
    assert!(matches!(broken, Outcome::No(ref r) if r.code == "unreadable"));
    let bad_version = rule().decide(&SourceFile::new("Cargo.lock", &lock("not-a-version")));
    assert!(matches!(bad_version, Outcome::No(ref r) if r.code == "unreadable"));
    assert_eq!(rule().name(), "security-floor");
}

#[test]
fn a_floor_file_is_read_strictly() {
    let row = |extra: &str| {
        format!(
            "changed_by = \"a\"\n[[floor]]\ncrate = \"fs-a\"\nfirst_good = \"1.0.0\"\nreason = \"r\"\nadvisory = \"v\"\n{extra}"
        )
    };
    assert!(parse_floor(&row("")).is_ok());
    for (text, why) in [
        (row("colour = \"x\"\n"), "unknown key"),
        ("changed_by = \"a\"\n[[floor]]\ncrate = \"serde\"\nfirst_good = \"1.0.0\"\nreason = \"r\"\nadvisory = \"v\"\n".to_owned(), "not ours"),
        (row("").replace("1.0.0", "^1"), "a range"),
        (row("").replace("1.0.0", "1.0.0-rc.1"), "a pre-release"),
        (format!("{}{}", row(""), "[[floor]]\ncrate = \"fs-a\"\nfirst_good = \"2.0.0\"\nreason = \"r\"\nadvisory = \"v\"\n"), "twice"),
        ("flaw = 1\n".to_owned(), "top-level key"),
        ("not toml [".to_owned(), "toml"),
    ] {
        assert!(parse_floor(&text).is_err(), "{why}");
    }
}

#[test]
fn a_floor_file_with_the_same_crate_in_two_spellings_is_refused() {
    let file = "changed_by = \"x\"\n[[floor]]\ncrate = \"fs-a-b\"\nfirst_good = \"1.0.0\"\nreason = \"r\"\nadvisory = \"a\"\n[[floor]]\ncrate = \"fs-a_b\"\nfirst_good = \"1.0.1\"\nreason = \"r\"\nadvisory = \"a\"\n";
    let problem = fs_operator_code::parse_floor(file).expect_err("two spellings of one crate");
    assert!(problem.contains("more than one floor row"), "{problem}");
}
