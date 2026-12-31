//! Runs clippy with the central list and keeps what it says, as the evidence of the rule `door-use`.
//!
//! Pattern: Adapter – the port to `cargo clippy` and its messages; the judgement is the rule's, never this file's.

use std::collections::BTreeSet;
use std::path::Path;
use std::process::{Command, Stdio};

use cargo_metadata::{Message, Metadata, MetadataCommand, Package};
use fs_operator_code::{DoorEvidence, DoorUse};

use crate::Options;
use crate::list::{CANARY, CentralList};

fn backticked(text: &str) -> Option<&str> {
    text.split('`').nth(1)
}

fn defines(package: &Package, path: &str) -> bool {
    path.split("::").next() == Some(package.name.replace('-', "_").as_str())
}

fn target_kinds(package: &Package) -> (bool, bool) {
    let has = |wanted: &[&str]| {
        package.targets.iter().any(|target| {
            target
                .kind
                .iter()
                .any(|kind| wanted.contains(&kind.as_str()))
        })
    };
    (
        has(&["lib", "rlib", "dylib", "cdylib", "staticlib", "proc-macro"]),
        has(&["bin"]),
    )
}

/// `cargo metadata` of the workspace with every feature on.
///
/// # Errors
/// cargo could not run.
pub fn metadata(options: &Options) -> Result<Metadata, String> {
    let mut command = MetadataCommand::new();
    command.current_dir(&options.root);
    let mut extra = vec!["--all-features".to_owned()];
    if options.locked {
        extra.push("--locked".to_owned());
    }
    command
        .other_options(extra)
        .exec()
        .map_err(|why| format!("cargo metadata: {why}"))
}

/// `cargo clippy` over the chosen targets, with the central list and the two lints forced.
fn clippy_command(options: &Options, libs: bool, bins: bool) -> Result<Command, String> {
    let conf = options
        .conf
        .canonicalize()
        .map_err(|why| format!("{}: {why}", options.conf.display()))?;
    // the value goes into a TOML string of a `--config` argument: a quote in the path would break it (it fails, never passes), so it is refused
    if conf.to_string_lossy().contains('\'') {
        return Err(format!(
            "{}: a single quote in the folder of the central list",
            conf.display()
        ));
    }
    let mut command = Command::new(std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_owned()));
    command.current_dir(&options.root).args([
        "clippy",
        "--all-features",
        "--keep-going",
        "--message-format=json",
    ]);
    if options.packages.is_empty() {
        command.arg("--workspace");
    }
    for package in &options.packages {
        command.args(["-p", package]);
    }
    if libs {
        command.arg("--lib");
    }
    if bins {
        command.arg("--bins");
    }
    if options.locked {
        command.arg("--locked");
    }
    // forced twice: the variable for clippy, `--config` so that an `[env]` table of a config file above the repo cannot replace it
    command.env("CLIPPY_CONF_DIR", &conf);
    command
        .arg("--config")
        .arg(format!("env.CLIPPY_CONF_DIR.value='{}'", conf.display()));
    command.args(["--config", "env.CLIPPY_CONF_DIR.force=true"]);
    command.args([
        "--",
        "--force-warn",
        "clippy::disallowed_methods",
        "--force-warn",
        "clippy::disallowed_fields",
    ]);
    Ok(command)
}

/// Runs clippy over the libraries and binaries; `None` = no guarded crate is in the dependency graph.
///
/// # Errors
/// cargo could not run or failed.
pub fn run(
    options: &Options,
    list: &CentralList,
    meta: &Metadata,
) -> Result<Option<DoorEvidence>, String> {
    let guarded = list.crates();
    if !meta
        .packages
        .iter()
        .any(|package| guarded.contains(&package.name))
    {
        return Ok(None);
    }
    let selected: Vec<&Package> = meta
        .workspace_packages()
        .into_iter()
        .filter(|package| options.packages.is_empty() || options.packages.contains(&package.name))
        .collect();
    let (libs, bins) = selected
        .iter()
        .map(|package| target_kinds(package))
        .fold((false, false), |a, b| (a.0 || b.0, a.1 || b.1));
    if !libs && !bins {
        return Err("no library or binary target to check".to_owned());
    }
    let mut command = clippy_command(options, libs, bins)?;
    command.stdout(Stdio::piped()).stderr(Stdio::inherit());
    let output = command
        .output()
        .map_err(|why| format!("cargo clippy: {why}"))?;
    let (mut evidence, reported) = read(&output.stdout, meta, list)?;
    for package in &meta.packages {
        let highest = evidence
            .versions
            .entry(package.name.clone())
            .or_insert_with(|| package.version.clone());
        if package.version > *highest {
            *highest = package.version.clone();
        }
    }
    if !output.status.success() {
        return Err("cargo clippy failed: the doors were not checked".to_owned());
    }
    evidence.silent = selected
        .iter()
        .filter(|package| {
            let (lib, bin) = target_kinds(package);
            (lib || bin) && !reported.contains(&package.name)
        })
        .map(|package| package.name.clone())
        .collect();
    Ok(Some(evidence))
}

/// Sorts the messages of clippy; the second value: the packages that reported the canary.
fn read(
    stdout: &[u8],
    meta: &Metadata,
    list: &CentralList,
) -> Result<(DoorEvidence, BTreeSet<String>), String> {
    let mut evidence = DoorEvidence::default();
    let mut reported = BTreeSet::new();
    let mut unresolved = BTreeSet::new();
    let mut uses = BTreeSet::new();
    for message in Message::parse_stream(stdout) {
        let Message::CompilerMessage(found) = message.map_err(|why| why.to_string())? else {
            continue;
        };
        let Some(package) = meta
            .packages
            .iter()
            .find(|package| package.id == found.package_id)
        else {
            continue;
        };
        let diagnostic = found.message;
        if diagnostic.message.contains("does not refer to a reachable") {
            match backticked(&diagnostic.message) {
                Some(CANARY) => {
                    reported.insert(package.name.clone());
                }
                // inside the crate that defines a path, clippy cannot resolve it through the re-exports: those uses are NOT checked
                // (the defining crate is the door itself); a typo still shows in every crate that depends on it
                Some(path) if list.paths.contains(path) && !defines(package, path) => {
                    unresolved.insert(path.to_owned());
                }
                _ => {}
            }
            continue;
        }
        let code = diagnostic.code.as_ref().map(|code| code.code.as_str());
        if !matches!(
            code,
            Some("clippy::disallowed_methods" | "clippy::disallowed_fields")
        ) {
            if matches!(
                diagnostic.level,
                cargo_metadata::diagnostic::DiagnosticLevel::Error
            ) {
                eprintln!("{}", diagnostic.rendered.unwrap_or(diagnostic.message));
            }
            continue;
        }
        let (Some(path), Some(span)) = (
            backticked(&diagnostic.message),
            diagnostic.spans.iter().find(|span| span.is_primary),
        ) else {
            return Err(format!("unreadable clippy message: {}", diagnostic.message));
        };
        // a caller's own list is not read in this run, so every use names a path of the central one
        uses.insert(DoorUse {
            file: relative(&span.file_name, meta.workspace_root.as_std_path()),
            line: u32::try_from(span.line_start).unwrap_or(u32::MAX),
            column: u32::try_from(span.column_start).unwrap_or(u32::MAX),
            path: path.to_owned(),
            package: package.name.clone(),
        });
    }
    evidence.uses = uses.into_iter().collect();
    evidence.unresolved = unresolved.into_iter().collect();
    Ok((evidence, reported))
}

fn relative(file: &str, root: &Path) -> String {
    let path = Path::new(file);
    path.strip_prefix(root)
        .unwrap_or(path)
        .to_string_lossy()
        .replace('\\', "/")
}
