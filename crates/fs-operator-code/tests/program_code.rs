//! Rows of the rule `code-in-program`: what is code in a program (by path, by the first lines) and what is not.
//!
//! Pattern: Table of cases – a path and a head in, the message key of the reason out (or a clean list).

use fs_core_operators::{Operator, Outcome};
use fs_object_finding::Level;
use fs_operator_code::{CodeInProgram, SourceFile};

fn reason(path: &str, text: &str) -> Option<String> {
    match CodeInProgram.decide(&SourceFile::new(path, text)) {
        Outcome::Yes(list) => {
            assert!(list.len() <= 1, "one finding at most: {list:?}");
            list.first().map(|finding| {
                assert_eq!(finding.level, Level::Error);
                assert_eq!(finding.rule.as_str(), "code-in-program");
                assert_eq!(finding.place.to_string(), format!("{path}:1:1"));
                finding.text.clone()
            })
        }
        other => panic!(
            "code-in-program has an opinion on every file: {:?}",
            other.forget()
        ),
    }
}

#[test]
fn a_path_that_says_code_is_a_finding() {
    let rows = [
        ("src/lib.rs", "rust-source"),
        ("build.rs", "rust-source"),
        ("tests/a.RS", "rust-source"),
        ("Cargo.toml", "cargo-manifest"),
        ("sub/Cargo.lock", "cargo-lock"),
        (".cargo/config.toml", "cargo-config"),
        ("a/.cargo/x", "cargo-config"),
        ("rust-toolchain", "toolchain"),
        ("rust-toolchain.toml", "toolchain"),
        (".gitmodules", "submodules"),
        ("tools/run.sh", "code-file"),
        ("a.PY", "code-file"),
        ("a.ts", "code-file"),
        ("a.wasm", "code-file"),
    ];
    for (path, expected) in rows {
        assert_eq!(reason(path, "").as_deref(), Some(expected), "{path}");
    }
}

#[test]
fn the_first_lines_say_code_under_another_name() {
    assert_eq!(
        reason("data.txt", "// a comment\n\nuse std::fmt;\n").as_deref(),
        Some("rust-content")
    );
    assert_eq!(
        reason("data.txt", "#![deny(missing_docs)]\n").as_deref(),
        Some("rust-content")
    );
    assert_eq!(
        reason("run", "#!/usr/bin/env cargo\nfn main() {}\n").as_deref(),
        Some("rust-content")
    );
    assert_eq!(
        reason("run", "#!/bin/sh\necho\n").as_deref(),
        Some("code-file")
    );
    assert_eq!(
        reason("run", "\u{feff}#!/usr/bin/python3\n").as_deref(),
        Some("code-file")
    );
    assert_eq!(
        reason("pkg.toml", "name = \"x\"\n[package]\nname = \"y\"\n").as_deref(),
        Some("cargo-table")
    );
    assert_eq!(
        reason("w.toml", "[workspace]\nmembers = []\n").as_deref(),
        Some("cargo-table")
    );
}

#[test]
fn descriptions_texts_and_data_are_clean() {
    let rows = [
        (
            "program.toml",
            "format = \"fs-program/1\"\nname = \"tasks\"\n",
        ),
        ("README.md", "# Tasks\n\nA program.\n"),
        ("texts/en.mf2", "hello = Hello\n"),
        ("icons/tasks.svg", "<svg/>\n"),
        ("CHANGELOG.md", "## 0.1.0\n"),
        ("sample/a.json", "{}\n"),
        ("data.txt", "// only a comment\n"),
    ];
    for (path, text) in rows {
        assert_eq!(reason(path, text), None, "{path}");
    }
}

#[test]
fn the_rule_names_itself() {
    assert_eq!(CodeInProgram.name(), "code-in-program");
}
