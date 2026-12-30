//! The command `fs-check-code`: `fs-check-code <checkout> [--program] [--licences KNOWN ALLOWED EXCEPTIONS] [--floor FILE] [--german-words FILE] [--identity ADDRESS BASE] [--blinc-approved FILE TODAY] [--blinc-program]`.
//!
//! Pattern: Command – reads the arguments and the data files, runs `check_files`, prints the report, ends with 0 only when the report is
//! clean (no error, no refusal, every rule ran).

use std::path::PathBuf;
use std::process::ExitCode;

use fs_operator_code::{BlincApproval, parse_floor};
use fs_tool_check_code::{
    Identity, Licences, Settings, check_files, read_checkout, read_commits, read_frozen, read_ids,
};

fn read(path: &str) -> Result<String, String> {
    std::fs::read_to_string(path).map_err(|why| format!("{path}: {why}"))
}

fn settings(args: &[String]) -> Result<(PathBuf, Settings), String> {
    let mut settings = Settings::default();
    let mut root = None;
    let mut identities: Vec<(String, String)> = Vec::new();
    let mut rest = args.iter();
    while let Some(arg) = rest.next() {
        let mut next = |what: &str| rest.next().ok_or_else(|| format!("{arg} needs {what}"));
        match arg.as_str() {
            "--program" => settings.program = true,
            "--blinc-program" => settings.blinc_program = true,
            "--licences" => {
                let known = read_ids(&read(next("a known file")?)?);
                let allowed = read_ids(&read(next("an allowed file")?)?);
                let exceptions = read_ids(&read(next("an exceptions file")?)?);
                settings.licences = Some(Licences {
                    known,
                    allowed,
                    exceptions,
                });
            }
            "--floor" => settings.floor = Some(parse_floor(&read(next("a floor file")?)?)?),
            "--german-words" => {
                settings.german_words = Some(read_ids(&read(next("a word file")?)?));
            }
            "--blinc-approved" => {
                let approved = read(next("an approved file")?)?;
                let today = next("a date YYYY-MM-DD")?;
                settings.blinc = Some(BlincApproval::parse(&approved, today)?);
            }
            "--identity" => {
                let address = next("an address")?.clone();
                let base = next("a base revision")?.clone();
                identities.push((address, base));
            }
            other if root.is_none() && !other.starts_with("--") => {
                root = Some(PathBuf::from(other));
            }
            other => return Err(format!("unknown argument {other}")),
        }
    }
    let root: PathBuf = root.ok_or("the checkout folder is missing")?;
    settings.frozen = read_frozen(&root);
    if identities.len() > 1 {
        return Err("--identity is given once".to_owned());
    }
    if let Some((address, base)) = identities.pop() {
        let commits = read_commits(&root, &base)?;
        settings.identity = Some(Identity { address, commits });
    }
    Ok((root, settings))
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (root, settings) = match settings(&args) {
        Ok(pair) => pair,
        Err(why) => {
            eprintln!("fs-check-code: {why}");
            return ExitCode::from(2);
        }
    };
    let checkout = match read_checkout(&root, settings.program) {
        Ok(checkout) => checkout,
        Err(why) => {
            eprintln!("fs-check-code: {}: {why}", root.display());
            return ExitCode::from(2);
        }
    };
    let report = check_files(&checkout.files, &settings, checkout.left_out);
    print!("{}", report.text());
    if report.is_clean() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}
