//! The rule `german-word-in-name`: no German word in the name of a file or a folder (the names of the code are English; a German name is
//! renamed when it is touched). The list of words is DATA handed to the rule, never a list in code; a part of the path counts when it equals a
//! word of the list (lower case), parts are cut at `/`, `-`, `_` and `.`. Text inside a file is not read: quoting German is allowed.
//!
//! Pattern: Check (pure rule over a source file) with its data as a constructor argument.

use std::collections::BTreeSet;

use fs_core_operators::{Check, Operator, Outcome};
use fs_object_finding::{Finding, Level};

use crate::SourceFile;
use crate::finding::at_line;

/// The rule `german-word-in-name`, over the list of words it was given.
#[derive(Clone, Debug, Default)]
pub struct GermanWords {
    words: BTreeSet<String>,
}

impl GermanWords {
    /// The rule over `words` (compared in lower case).
    #[must_use]
    pub fn new<'a>(words: impl IntoIterator<Item = &'a str>) -> Self {
        Self {
            words: words.into_iter().map(str::to_lowercase).collect(),
        }
    }

    /// How many words the list has.
    #[must_use]
    pub fn len(&self) -> usize {
        self.words.len()
    }

    /// True when the list has no word (the rule then finds nothing: it is NOT a check without data; a gate must not take an empty list).
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.words.is_empty()
    }
}

impl Operator for GermanWords {
    type Input = SourceFile;
    type Yes = Vec<Finding>;

    fn name(&self) -> &'static str {
        "german-word-in-name"
    }

    fn version(&self) -> u32 {
        1
    }

    fn decide(&self, input: &SourceFile) -> Outcome<Self::Yes> {
        if !input.has_valid_path() {
            return Outcome::no(self.name(), "path-bad");
        }
        if self.words.is_empty() {
            // no list, no opinion: an empty list must never look like a clean tree
            return Outcome::Nothing;
        }
        let found: Vec<Finding> = input
            .path()
            .split(['/', '-', '_', '.'])
            .filter(|part| !part.is_empty() && self.words.contains(&part.to_lowercase()))
            .map(|_| {
                at_line(
                    input,
                    1,
                    Level::Error,
                    "german-word-in-name",
                    "german-word-in-name",
                )
            })
            .collect();
        Outcome::Yes(found)
    }
}

impl Check<Finding> for GermanWords {}
