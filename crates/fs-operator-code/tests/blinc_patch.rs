//! Rows of the rule `blinc-patch`: a program takes Blinc only through `fs-components` pinned by tag or commit; patches, replaces, `paths` and
//! `[source]` entries that name Blinc or `fs-components` are findings; other files have no opinion.
//!
//! Pattern: Table of cases – a manifest or config text in, the finding keys out.

use fs_core_operators::{Operator, Outcome};
use fs_operator_code::{BlincPatch, SourceFile};

fn keys(path: &str, text: &str) -> Vec<String> {
    match BlincPatch.decide(&SourceFile::new(path, text)) {
        Outcome::Yes(list) => list.into_iter().map(|finding| finding.text).collect(),
        other => panic!("an answer with a list: {:?}", other.forget()),
    }
}

const GOOD: &str = "[dependencies]\nfs-components = { git = \"https://github.com/FreeSynergy-Net/fs-components\", tag = \"v1.0.0\" }\nserde = \"1\"\n";

#[test]
fn the_components_tag_or_commit_and_plain_crates_are_clean() {
    assert_eq!(keys("Cargo.toml", GOOD), Vec::<String>::new());
    let by_rev = "[dependencies]\nfs-components = { git = \"git@github.com:FreeSynergy/fs-components.git\", rev = \"0123abc\" }\n";
    assert_eq!(keys("crates/x/Cargo.toml", by_rev), Vec::<String>::new());
    let inherited = "[dependencies]\nfs-components = { workspace = true }\n";
    assert_eq!(keys("Cargo.toml", inherited), Vec::<String>::new());
}

#[test]
fn a_blinc_dependency_or_a_loose_pin_is_a_finding() {
    assert_eq!(
        keys("Cargo.toml", "[dependencies]\nblinc-core = \"0.1\"\n"),
        ["blinc-dependency"]
    );
    let renamed = "[dependencies]\nlayout = { package = \"blinc-layout\", version = \"1\" }\n";
    assert_eq!(keys("Cargo.toml", renamed), ["blinc-dependency"]);
    let branch = "[dependencies]\nfs-components = { git = \"https://github.com/FreeSynergy/fs-components\", branch = \"main\" }\n";
    assert_eq!(keys("Cargo.toml", branch), ["components-pin-bad"]);
    let rev_name = "[dependencies]\nfs-components = { git = \"https://github.com/FreeSynergy/fs-components\", rev = \"main\" }\n";
    assert_eq!(keys("Cargo.toml", rev_name), ["components-pin-bad"]);
    let plain = "[dependencies]\nfs-components = \"1\"\n";
    assert_eq!(keys("Cargo.toml", plain), ["components-pin-bad"]);
}

#[test]
fn a_fork_of_components_is_a_finding_and_so_is_a_patch_in_every_table() {
    let fork = "[dependencies]\nother = { git = \"https://github.com/someone/fs-components\", tag = \"v1\" }\n";
    assert_eq!(keys("Cargo.toml", fork), ["components-url-bad"]);
    let patch = "[patch.crates-io]\nfs-components = { path = \"../fs-components\" }\n[replace]\n\"blinc-core:0.1.0\" = { path = \"x\" }\n";
    assert_eq!(
        keys("Cargo.toml", patch),
        ["patch-forbidden", "patch-forbidden"]
    );
    let target = "[target.'cfg(unix)'.dependencies]\nblinc-core = \"0.1\"\n";
    assert_eq!(keys("Cargo.toml", target), ["blinc-dependency"]);
    let workspace = "[workspace.dependencies]\nblinc-core = \"0.1\"\n";
    assert_eq!(keys("Cargo.toml", workspace), ["blinc-dependency"]);
}

#[test]
fn a_cargo_config_may_not_patch_override_paths_or_swap_a_source() {
    let config = "paths = [\"../blinc\"]\n[source.vendored]\ndirectory = \"vendor/blinc\"\n[patch.'https://github.com/x/blinc']\nblinc-core = { path = \"y\" }\n";
    assert_eq!(
        keys(".cargo/config.toml", config),
        ["patch-forbidden", "paths-override", "source-forbidden"]
    );
    assert_eq!(
        keys("sub/.cargo/config", "[build]\njobs = 4\n"),
        Vec::<String>::new()
    );
    assert_eq!(
        keys(".cargo/config.toml", "paths = []\n"),
        Vec::<String>::new()
    );
}

#[test]
fn other_files_have_no_opinion_and_a_broken_manifest_is_a_finding() {
    assert!(matches!(
        BlincPatch.decide(&SourceFile::new("src/lib.rs", "blinc")),
        Outcome::Nothing
    ));
    assert!(matches!(
        BlincPatch.decide(&SourceFile::new("Cargo.lock", "x")),
        Outcome::Nothing
    ));
    assert_eq!(keys("Cargo.toml", "= = ="), ["not-toml"]);
}
