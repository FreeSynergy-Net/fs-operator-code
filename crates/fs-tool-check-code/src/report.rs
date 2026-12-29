//! The report of a run: the findings, the refusals, the rules that did not run and what the walk left out.
//!
//! Pattern: Value object – plain data with one text form (`path:line:column level rule key`) and one yes-or-no: a gate may pass only a
//! report with no error finding, no refusal and no rule that was asked for and did not run.

use std::fmt::Write as _;

use fs_object_finding::{Finding, Level};

/// One line of the report: a finding, or a refusal of a rule.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Line {
    /// A rule found something.
    Found(Finding),
    /// A rule could not judge a file (`rule`, `path`, `code`).
    Refused(String, String, String),
}

/// The report of one run.
#[derive(Debug, Default)]
pub struct Report {
    /// Findings and refusals, in the order the files and rules ran.
    pub lines: Vec<Line>,
    /// The rules that did not run because their data was not given.
    pub not_run: Vec<&'static str>,
    /// Files the walk left out (too large, not text).
    pub left_out: usize,
}

impl Report {
    /// True when nothing stops a gate: no error finding, no refusal, every rule ran and no file was left out unjudged.
    #[must_use]
    pub fn is_clean(&self) -> bool {
        // a file the walk left out was not judged: the report is not clean while any is left out
        self.not_run.is_empty()
            && self.left_out == 0
            && self.lines.iter().all(|line| match line {
                Line::Found(finding) => finding.level != Level::Error,
                Line::Refused(..) => false,
            })
    }

    /// The text form, one line each, then the rules that did not run and the files left out.
    #[must_use]
    pub fn text(&self) -> String {
        let mut out = String::new();
        for line in &self.lines {
            let _ = match line {
                Line::Found(f) => {
                    writeln!(out, "{} {} {} {}", f.place, f.level.word(), f.rule, f.text)
                }
                Line::Refused(rule, path, code) => writeln!(out, "{path} refused {rule} {code}"),
            };
        }
        for rule in &self.not_run {
            let _ = writeln!(out, "NOT RUN {rule} (its data was not given)");
        }
        if self.left_out > 0 {
            let _ = writeln!(
                out,
                "left out {} files (too large or not text)",
                self.left_out
            );
        }
        out
    }
}
