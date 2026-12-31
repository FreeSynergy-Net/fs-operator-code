//! Rows of the doors host that need no clippy run: the central list needs its canary, a caller config that could switch the gate off is
//! refused before anything runs, and a missing list is a run that did not happen, never green.
//!
//! Pattern: Fixture folder – a small checkout written under the target folder of the test run, never under `/tmp`.

use std::fs;
use std::path::PathBuf;

use fs_tool_check_doors::{CentralList, Options, check};

fn folder(name: &str) -> PathBuf {
    let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).expect("a folder");
    root
}

fn write(root: &std::path::Path, path: &str, text: &str) {
    let file = root.join(path);
    fs::create_dir_all(file.parent().expect("a parent")).expect("a folder");
    fs::write(file, text).expect("a file");
}

const LIST: &str = "disallowed-methods = [\n  { path = \"core::fs_doors_canary\" },\n  { path = \"fs_settings::Settings::save\" },\n]\ndisallowed-fields = [{ path = \"fs_settings::Admin::raw\" }]\n";
const ALLOW: &str = "";
const FEATURES: &str = "[[feature]]\npackage='kit'\nfeature='fake'\nreason='tests only'\n";

#[test]
fn the_central_list_needs_its_canary_and_names_the_guarded_crates() {
    let conf = folder("doors-list");
    write(&conf, "clippy.toml", LIST);
    let list = CentralList::read(&conf.join("clippy.toml")).expect("a list");
    assert_eq!(list.paths.len(), 2);
    assert_eq!(
        list.crates().into_iter().collect::<Vec<_>>(),
        ["fs-settings"]
    );
    write(
        &conf,
        "no-canary.toml",
        "disallowed-methods = [{ path = \"fs_settings::Settings::save\" }]\n",
    );
    assert!(CentralList::read(&conf.join("no-canary.toml")).is_err());
    write(
        &conf,
        "empty.toml",
        "disallowed-methods = [{ path = \"core::fs_doors_canary\" }]\n",
    );
    assert!(CentralList::read(&conf.join("empty.toml")).is_err());
}

fn options(root: PathBuf, conf: PathBuf) -> Options {
    Options {
        root,
        conf,
        repo: "r".to_owned(),
        packages: Vec::new(),
        locked: false,
    }
}

#[test]
fn a_caller_config_that_could_switch_the_gate_off_is_refused() {
    let conf = folder("doors-conf-a");
    write(&conf, "clippy.toml", LIST);
    write(&conf, "allow.toml", ALLOW);
    write(&conf, "features.toml", FEATURES);
    let root = folder("doors-root-a");
    write(
        &root,
        ".cargo/config.toml",
        "[env]\nCLIPPY_CONF_DIR = \"x\"\n",
    );
    let why = check(&options(root, conf)).expect_err("a refusal");
    assert!(why.contains("CLIPPY_CONF_DIR"), "{why}");
}

#[test]
fn a_missing_or_wrong_list_is_a_run_that_did_not_happen() {
    let conf = folder("doors-conf-b");
    let root = folder("doors-root-b");
    assert!(check(&options(root.clone(), conf.clone())).is_err());
    write(&conf, "clippy.toml", LIST);
    write(&conf, "allow.toml", "[[allow]]\nrepo='r'\n");
    write(&conf, "features.toml", FEATURES);
    assert!(check(&options(root, conf)).is_err());
}
