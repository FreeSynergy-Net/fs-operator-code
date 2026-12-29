//! The rule `code-in-program`: a program holds descriptions, manifest, texts, icon names, sample data and packaging, never code (the rule of
//! the programs: zero own code). A file is code when its path says so (Rust source, a Cargo file, a toolchain file, `.gitmodules`, a script or
//! source file of another language) or its first lines say so (Rust under another name, a script with a shebang, a `.toml` with a `[package]` or
//! `[workspace]` table). The caller hands over only the files of a PROGRAM repository (the bare names `fs-<name>`); this rule has an
//! opinion on every file it gets.
//!
//! Pattern: Check (pure rule over a source file); ported from the specification of `fs-program-rule` of the tool (path and text; the bytes and
//! the execute bit are cards).

use fs_object_finding::{Finding, Level};

use crate::SourceFile;
use crate::finding::at_line;

/// The rule `code-in-program`.
#[derive(Clone, Copy, Debug, Default)]
pub struct CodeInProgram;

/// Extensions of programming languages and scripts (besides `rs`): code under a name that says so.
const CODE_EXTENSIONS: &[&str] = &[
    "py", "pyw", "sh", "bash", "zsh", "ps1", "bat", "cmd", "js", "mjs", "cjs", "ts", "tsx", "jsx",
    "c", "cc", "cpp", "cxx", "h", "hpp", "go", "wasm", "rb", "pl", "php",
];

/// What the first code line of Rust text may start with (items, attributes, crate-root attributes).
const RUST_STARTS: &[&str] = &[
    "use ",
    "fn ",
    "mod ",
    "pub ",
    "pub(",
    "#![",
    "#[",
    "macro_rules!",
    "impl ",
    "impl<",
    "struct ",
    "enum ",
    "const ",
    "static ",
    "extern crate",
    "unsafe ",
    "async fn",
    "trait ",
];

/// Whether `text` is Rust: the first line that is not blank and not a comment starts like a Rust item or attribute (a BOM is ignored), or it is a
/// shebang naming cargo or rust-script.
fn looks_like_rust(text: &str) -> bool {
    for line in text.trim_start_matches('\u{feff}').lines() {
        let line = line.trim_start();
        if line.is_empty()
            || line.starts_with("//")
            || line.starts_with("/*")
            || line.starts_with('*')
        {
            continue;
        }
        if line.starts_with("#!") && !line.starts_with("#![") {
            return line.contains("cargo") || line.contains("rust-script");
        }
        return RUST_STARTS.iter().any(|start| line.starts_with(start));
    }
    false
}

/// A first line `#!` that is not the inner attribute `#![`: a script of some interpreter.
fn has_shebang(text: &str) -> bool {
    let text = text.trim_start_matches('\u{feff}');
    text.starts_with("#!") && !text.starts_with("#![")
}

fn extension_of(name: &str) -> Option<&str> {
    std::path::Path::new(name)
        .extension()
        .and_then(|extension| extension.to_str())
}

/// The message key of the reason a file is code, `None` when it is not.
fn why(file: &SourceFile) -> Option<&'static str> {
    let name = file.name();
    if file.path().split('/').any(|part| part == ".cargo") {
        return Some("cargo-config");
    }
    match name {
        "Cargo.toml" => return Some("cargo-manifest"),
        "Cargo.lock" => return Some("cargo-lock"),
        ".gitmodules" => return Some("submodules"),
        _ if name.starts_with("rust-toolchain") => return Some("toolchain"),
        _ => {}
    }
    let extension = extension_of(name);
    if extension.is_some_and(|x| x.eq_ignore_ascii_case("rs")) {
        return Some("rust-source");
    }
    if extension.is_some_and(|x| {
        CODE_EXTENSIONS
            .iter()
            .any(|code| x.eq_ignore_ascii_case(code))
    }) {
        return Some("code-file");
    }
    let text = file.text();
    if looks_like_rust(text) {
        return Some("rust-content");
    }
    if has_shebang(text) {
        return Some("code-file");
    }
    let manifest = extension.is_some_and(|x| x.eq_ignore_ascii_case("toml"))
        && text
            .lines()
            .any(|line| matches!(line.trim_end(), "[package]" | "[workspace]"));
    manifest.then_some("cargo-table")
}

#[allow(
    clippy::unnecessary_wraps,
    reason = "every rule answers with the same shape: Some(list), or None for no opinion; this rule has an opinion on every file"
)]
fn apply(file: &SourceFile) -> Option<Vec<Finding>> {
    Some(
        why(file)
            .map(|reason| at_line(file, 1, Level::Error, "code-in-program", reason))
            .into_iter()
            .collect(),
    )
}

check_rule!(CodeInProgram, "code-in-program", apply);
