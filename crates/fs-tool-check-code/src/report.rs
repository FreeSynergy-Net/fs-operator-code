//! The report of a run: the findings, the refusals, the rules that did not run and what the walk left out.
//!
//! Pattern: Value object – plain data with one text form (`path:line:column level rule key`) and one yes-or-no: a gate may pass only a
//! report with no error finding, no refusal and no rule that was asked for and did not run.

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
    /// True when nothing stops a gate: no error finding, no refusal, and every rule ran.
    #[must_use]
    pub fn is_clean(&self) -> bool {
        self.not_run.is_empty()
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
            match line {
                Line::Found(f) => out.push_str(&format!(
                    "{} {} {} {}\n",
                    f.place,
                    f.level.word(),
                    f.rule,
                    f.text
                )),
                Line::Refused(rule, path, code) => {
                    out.push_str(&format!("{path} refused {rule} {code}\n"));
                }
            }
        }
        for rule in &self.not_run {
            out.push_str(&format!("NOT RUN {rule} (its data was not given)\n"));
        }
        if self.left_out > 0 {
            out.push_str(&format!(
                "left out {} files (too large or not text)\n",
                self.left_out
            ));
        }
        out
    }
}
