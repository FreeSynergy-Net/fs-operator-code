//! The shadow run: the source rules over the checkouts of many repositories, written as a report, never a gate.
//!
//! Pattern: Process-free host – the test is the host of the pure rules: it reads the files, hands over path and text and writes what the
//! rules answered; the old tool runs over the same checkouts and the two reports are compared by hand or by a script. The row is ignored:
//! it needs two settings and reads the disk. Run it so:
//! `FS_SHADOW_REPOS=<file with one checkout folder per line> FS_SHADOW_REPORT=<report file> cargo test -p fs-operator-code --test shadow_run -- --ignored`
//! Each report line is `repo<TAB>path<TAB>line<TAB>level<TAB>rule<TAB>message key`, sorted.

use std::fmt::Write as _;
use std::fs;
use std::path::Path;

use fs_core_operators::{Check, Outcome};
use fs_object_finding::Finding;
use fs_operator_code::{
    FileLength, LicencePolicy, ModuleDoc, NoLogicInLib, PatternLine, SourceFile,
};

/// The ids of a plain list file named by the environment variable `name` (one id per line, `#` starts a comment line); `None` when the
/// variable is not set or the file cannot be read.
fn ids(name: &str) -> Option<Vec<String>> {
    let text = fs::read_to_string(std::env::var_os(name)?).ok()?;
    Some(
        text.lines()
            .map(str::trim)
            .filter(|line| !line.is_empty() && !line.starts_with('#'))
            .map(str::to_owned)
            .collect(),
    )
}

/// The folders the old tool does not enter either.
const SKIPPED: [&str; 3] = [".git", "target", "node_modules"];

fn rust_files(folder: &Path, out: &mut Vec<std::path::PathBuf>) {
    let Ok(entries) = fs::read_dir(folder) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let name = entry.file_name();
        if path.is_dir() {
            if !SKIPPED.iter().any(|skipped| name == *skipped) {
                rust_files(&path, out);
            }
        } else if path.extension().is_some_and(|extension| extension == "rs")
            || name == "Cargo.toml"
        {
            out.push(path);
        }
    }
}

fn decide<C: Check<Finding, Input = SourceFile>>(rule: &C, file: &SourceFile) -> Vec<Finding> {
    match rule.decide(file) {
        Outcome::Yes(list) => list,
        _ => Vec::new(),
    }
}

#[test]
#[ignore = "reads the checkouts named by FS_SHADOW_REPOS and writes FS_SHADOW_REPORT"]
fn the_source_rules_over_many_checkouts_are_written_as_a_report() {
    let (Some(list), Some(report)) = (
        std::env::var_os("FS_SHADOW_REPOS"),
        std::env::var_os("FS_SHADOW_REPORT"),
    ) else {
        eprintln!("NOT RUN: FS_SHADOW_REPOS and FS_SHADOW_REPORT are not set");
        return;
    };
    // the licence rule runs only when its three lists are given (FS_SHADOW_KNOWN, FS_SHADOW_ALLOWED, FS_SHADOW_EXCEPTIONS)
    let licence = match (
        ids("FS_SHADOW_KNOWN"),
        ids("FS_SHADOW_ALLOWED"),
        ids("FS_SHADOW_EXCEPTIONS"),
    ) {
        (Some(known), Some(allowed), Some(exceptions)) => Some(LicencePolicy::new(
            known.iter().map(String::as_str),
            allowed.iter().map(String::as_str),
            exceptions.iter().map(String::as_str),
        )),
        _ => None,
    };
    let mut lines = Vec::new();
    for repo in fs::read_to_string(list)
        .expect("the list of checkouts")
        .lines()
    {
        let root = Path::new(repo.trim());
        let name = root
            .file_name()
            .map_or_else(String::new, |n| n.to_string_lossy().into_owned());
        let mut files = Vec::new();
        rust_files(root, &mut files);
        for path in files {
            let Ok(text) = fs::read_to_string(&path) else {
                continue;
            };
            let Ok(relative) = path.strip_prefix(root) else {
                continue;
            };
            let relative = relative.to_string_lossy().replace('\\', "/");
            let file = SourceFile::new(&relative, &text);
            let mut found = decide(&FileLength, &file);
            found.extend(decide(&ModuleDoc, &file));
            found.extend(decide(&PatternLine, &file));
            found.extend(decide(&NoLogicInLib, &file));
            if let Some(rule) = &licence {
                found.extend(decide(rule, &file));
            }
            for finding in found {
                let mut line = String::new();
                let _ = write!(
                    line,
                    "{name}\t{}\t{}\t{}\t{}\t{}",
                    finding.place.path(),
                    finding.place.start().line(),
                    finding.level.word(),
                    finding.rule,
                    finding.text
                );
                lines.push(line);
            }
        }
    }
    lines.sort();
    fs::write(report, lines.join("\n") + "\n").expect("the report file");
}
