//! `fs-tool-check-doors <repo root> --conf <dir> [--repo <name>] [--locked] [-p <package>]...`: rc 0 green, 1 findings, 2 could not run.
//!
//! Pattern: Command – reads the arguments, runs `check`, prints the findings, ends with 0 only when there is no error.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use fs_object_finding::Level;
use fs_tool_check_doors::{Options, check};

/// `GITHUB_REPOSITORY` (a caller cannot set it), else the name of `origin`, else the folder.
fn repo_name(root: &Path) -> String {
    let from_ci = std::env::var("GITHUB_REPOSITORY").ok();
    let from_git = || {
        let out = std::process::Command::new("git")
            .arg("-C")
            .arg(root)
            .args(["remote", "get-url", "origin"])
            .output()
            .ok()?;
        out.status
            .success()
            .then(|| String::from_utf8_lossy(&out.stdout).into_owned())
    };
    let url = from_ci
        .or_else(from_git)
        .unwrap_or_else(|| root.display().to_string());
    url.trim()
        .trim_end_matches('/')
        .trim_end_matches(".git")
        .rsplit(['/', ':'])
        .next()
        .unwrap_or_default()
        .to_owned()
}

fn options() -> Result<Options, String> {
    let mut args = std::env::args().skip(1);
    let (mut root, mut conf, mut repo, mut packages, mut locked) =
        (None, None, None, Vec::new(), false);
    while let Some(arg) = args.next() {
        let mut value = || args.next().ok_or(format!("{arg} needs a value"));
        match arg.as_str() {
            "--conf" => conf = Some(PathBuf::from(value()?)),
            "--repo" => repo = Some(value()?),
            "-p" => packages.push(value()?),
            "--locked" => locked = true,
            _ if root.is_none() && !arg.starts_with('-') => root = Some(PathBuf::from(arg)),
            _ => return Err(format!("unknown argument {arg}")),
        }
    }
    let (Some(root), Some(conf)) = (root, conf) else {
        return Err("usage: fs-tool-check-doors <repo root> --conf <dir> [--repo <name>] [--locked] [-p <package>]".to_owned());
    };
    let repo = repo.unwrap_or_else(|| repo_name(&root));
    Ok(Options {
        root,
        conf,
        repo,
        packages,
        locked,
    })
}

fn main() -> ExitCode {
    match options().and_then(|options| check(&options)) {
        Ok(found) => {
            for finding in &found {
                println!(
                    "{} {} {} {}",
                    finding.place,
                    finding.level.word(),
                    finding.rule,
                    finding.text
                );
            }
            let red = found
                .iter()
                .filter(|finding| finding.level == Level::Error)
                .count();
            println!("doors: {} findings, {red} red", found.len());
            if red == 0 {
                ExitCode::SUCCESS
            } else {
                ExitCode::from(1)
            }
        }
        Err(error) => {
            eprintln!("doors gate NOT RUN: {error}");
            ExitCode::from(2)
        }
    }
}
