//! The data of the rule `blinc-lock`: which Blinc sources a program may have in its `Cargo.lock`. Two classes: CORE (the mirror of Blinc at an
//! approved `fs-blinc-<n>` tag with the full commit it peels to) and EXTRA (four fixed add-on crates at an approved tag). An entry may expire:
//! from the day AFTER its date it approves nothing and is a finding itself.
//!
//! Pattern: Value object with a strict reader – the file format of `blinc-approved.txt`: `<tag> <40-hex sha>` or
//! `extra <name> <tag> <40-hex sha> # base <40-hex sha>`, a comment may say `expires YYYY-MM-DD`; today's date is given by the caller.

/// The add-on crates of class EXTRA, fixed in code (a fifth needs a code change with a review).
pub const EXTRA_NAMES: [&str; 4] = [
    "blinc_noise",
    "blinc_canvas_kit",
    "blinc_portal_ui",
    "blinc_node_editor",
];

/// One approved tag of class CORE.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CoreEntry {
    /// The tag, `fs-blinc-<major>[.<minor>]`.
    pub tag: String,
    /// The full commit the tag peels to.
    pub sha: String,
    /// The last day the entry counts (`YYYY-MM-DD`), if it expires.
    pub expires: Option<String>,
}

/// One approved tag of class EXTRA.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExtraEntry {
    /// The crate name, one of [`EXTRA_NAMES`].
    pub name: String,
    /// The tag, `fs-<name>-<x.y.z>-<n>`.
    pub tag: String,
    /// The full commit the tag peels to.
    pub sha: String,
    /// The last day the entry counts, if it expires.
    pub expires: Option<String>,
}

/// The approval: both classes and the day it is judged on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BlincApproval {
    /// Class CORE.
    pub core: Vec<CoreEntry>,
    /// Class EXTRA.
    pub extra: Vec<ExtraEntry>,
    /// Today, `YYYY-MM-DD` (given by the caller: a rule never reads the clock).
    pub today: String,
}

pub(crate) fn is_sha(text: &str) -> bool {
    text.len() == 40 && text.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

pub(crate) fn is_date(text: &str) -> bool {
    let b = text.as_bytes();
    b.len() == 10
        && b.iter().enumerate().all(|(i, c)| {
            if i == 4 || i == 7 {
                *c == b'-'
            } else {
                c.is_ascii_digit()
            }
        })
}

/// `fs-blinc-3` or `fs-blinc-3.6`.
fn is_core_tag(tag: &str) -> bool {
    let Some(rest) = tag.strip_prefix("fs-blinc-") else {
        return false;
    };
    let mut parts = rest.split('.');
    let digits =
        |p: Option<&str>| p.is_some_and(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()));
    digits(parts.next()) && parts.clone().count() <= 1 && parts.all(|p| digits(Some(p)))
}

/// `fs-<name>-<x.y.z>-<n>` for the crate `name`: the version part of the tag.
pub(crate) fn extra_tag_version<'a>(tag: &'a str, name: &str) -> Option<&'a str> {
    let rest = tag
        .strip_prefix("fs-")?
        .strip_prefix(name)?
        .strip_prefix('-')?;
    let (version, number) = rest.rsplit_once('-')?;
    let numeric = |t: &str| !t.is_empty() && t.bytes().all(|b| b.is_ascii_digit());
    (version.split('.').count() == 3 && version.split('.').all(numeric) && numeric(number))
        .then_some(version)
}

fn expiry(comment: &str, number: usize) -> Result<Option<String>, String> {
    let mut words = comment.split_whitespace();
    while let Some(word) = words.next() {
        if word == "expires" {
            let date = words.next().unwrap_or_default();
            return if is_date(date) {
                Ok(Some(date.to_owned()))
            } else {
                Err(format!("line {number}: bad expiry date `{date}`"))
            };
        }
    }
    Ok(None)
}

impl BlincApproval {
    /// Reads the approved file. `today` is `YYYY-MM-DD`.
    ///
    /// # Errors
    /// A sentence naming the first bad line: a shape other than the two above, a name outside [`EXTRA_NAMES`], a bad sha or date, a duplicate.
    pub fn parse(text: &str, today: &str) -> Result<Self, String> {
        if !is_date(today) {
            return Err(format!("today `{today}` is not YYYY-MM-DD"));
        }
        let (mut core, mut extra): (Vec<CoreEntry>, Vec<ExtraEntry>) = (Vec::new(), Vec::new());
        for (index, line) in text.lines().enumerate() {
            let number = index + 1;
            let (entry, comment) = line.split_once('#').unwrap_or((line, ""));
            let words: Vec<&str> = entry.split_whitespace().collect();
            let expires = expiry(comment, number)?;
            match words.as_slice() {
                [] => {}
                ["extra", name, tag, sha] => {
                    let base = comment
                        .split_whitespace()
                        .skip_while(|w| *w != "base")
                        .nth(1);
                    if !EXTRA_NAMES.contains(name)
                        || extra_tag_version(tag, name).is_none()
                        || !is_sha(sha)
                        || !base.is_some_and(is_sha)
                    {
                        return Err(format!(
                            "line {number}: not `extra <name> fs-<name>-<x.y.z>-<n> <sha> # base <sha>`"
                        ));
                    }
                    if extra.iter().any(|e| e.name == *name && e.tag == *tag) {
                        return Err(format!("line {number}: extra {name} {tag} listed twice"));
                    }
                    extra.push(ExtraEntry {
                        name: (*name).to_owned(),
                        tag: (*tag).to_owned(),
                        sha: (*sha).to_owned(),
                        expires,
                    });
                }
                [tag, sha] if is_core_tag(tag) && is_sha(sha) => {
                    if core.iter().any(|c| c.tag == *tag) {
                        return Err(format!("line {number}: tag {tag} listed twice"));
                    }
                    core.push(CoreEntry {
                        tag: (*tag).to_owned(),
                        sha: (*sha).to_owned(),
                        expires,
                    });
                }
                _ => return Err(format!("line {number}: not `<tag> <40-hex sha>`")),
            }
        }
        if core.is_empty() && extra.is_empty() {
            return Err("the approved file has no entry".to_owned());
        }
        Ok(Self {
            core,
            extra,
            today: today.to_owned(),
        })
    }

    /// True when an entry with this last day no longer counts.
    pub(crate) fn expired(&self, expires: Option<&String>) -> bool {
        expires.is_some_and(|date| date.as_str() < self.today.as_str())
    }
}
