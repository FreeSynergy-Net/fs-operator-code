//! Running the rules over the files: every rule that has its data, every file, the answers collected.
//!
//! Pattern: Interpreter-free loop – a rule is an operator; `Yes` gives findings, `No` a refusal, `Nothing` no opinion (skipped).

use fs_core_operators::{Check, Operator, Outcome};
use fs_object_finding::Finding;
use fs_operator_code::{
    BlincLock, BlincPatch, CodeInProgram, CommitIdentity, FileLength, GermanWords, LicencePolicy,
    ModuleDoc, NoLogicInLib, PatternLine, SecurityFloor, SourceFile,
};

use crate::report::{Line, Report};
use crate::settings::Settings;

fn apply<C: Check<Finding, Input = SourceFile>>(rule: &C, file: &SourceFile, report: &mut Report) {
    match rule.decide(file) {
        Outcome::Yes(list) => report.lines.extend(list.into_iter().map(Line::Found)),
        Outcome::No(why) => report.lines.push(Line::Refused(
            rule.name().to_owned(),
            file.path().to_owned(),
            why.code,
        )),
        _ => {}
    }
}

/// Runs the rules over `files`. The source rules always run; `code-in-program` runs for a program; the three rules with data run when
/// their data is in `settings`, else they are listed in `not_run`.
#[must_use]
pub fn check_files(files: &[SourceFile], settings: &Settings, left_out: usize) -> Report {
    let mut report = Report {
        left_out,
        ..Report::default()
    };
    let german = settings
        .german_words
        .as_ref()
        .map(|words| GermanWords::new(words.iter().map(String::as_str)));
    let licence = settings.licences.as_ref().map(|l| {
        LicencePolicy::new(
            l.known.iter().map(String::as_str),
            l.allowed.iter().map(String::as_str),
            l.exceptions.iter().map(String::as_str),
        )
    });
    let floor = settings.floor.clone().map(SecurityFloor::new);
    let blinc = settings.blinc.clone().map(BlincLock::new);
    for (given, name) in [
        (german.is_some(), "german-word-in-name"),
        (licence.is_some(), "licence-policy"),
        (floor.is_some(), "security-floor"),
        (settings.identity.is_some(), "commit-identity"),
        (settings.blinc.is_some(), "blinc-lock"),
    ] {
        if !given {
            report.not_run.push(name);
        }
    }
    for (place, code) in &settings.frozen.refused {
        report.lines.push(Line::Refused(
            "frozen-folder".to_owned(),
            place.clone(),
            code.clone(),
        ));
    }
    for file in files {
        apply(&FileLength, file, &mut report);
        apply(&ModuleDoc, file, &mut report);
        if !settings.frozen.folders.covers(file.path()) {
            apply(&PatternLine, file, &mut report);
        }
        apply(&NoLogicInLib, file, &mut report);
        if settings.program {
            apply(&CodeInProgram, file, &mut report);
        }
        if let Some(rule) = &german {
            apply(rule, file, &mut report);
        }
        if let Some(rule) = &licence {
            apply(rule, file, &mut report);
        }
        if let Some(rule) = &floor {
            apply(rule, file, &mut report);
        }
        if let Some(rule) = &blinc {
            apply(rule, file, &mut report);
        }
        if settings.blinc_program {
            apply(&BlincPatch, file, &mut report);
        }
    }
    if let Some(identity) = &settings.identity {
        match CommitIdentity::new(&identity.address) {
            Some(rule) => {
                if let Outcome::Yes(list) = rule.decide(&identity.commits) {
                    report.lines.extend(list.into_iter().map(Line::Found));
                }
            }
            None => report.lines.push(Line::Refused(
                "commit-identity".to_owned(),
                "history".to_owned(),
                "address-empty".to_owned(),
            )),
        }
    }
    report
}
