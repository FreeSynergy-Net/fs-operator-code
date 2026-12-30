//! `CommitList`: the input of the rule `commit-identity`: the commits of a range as the host read them from the history.
//!
//! Pattern: Value object – plain data; the host runs `git log --format='%H %ae %ce' <base>..HEAD` and hands over the lines, a rule never
//! starts a process.

/// One commit: the full hash, the author address and the committer address.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CommitLine {
    /// The full commit hash (40 lower case hex digits).
    pub hash: String,
    /// The address of the author.
    pub author: String,
    /// The address of the committer.
    pub committer: String,
}

/// The commits of a range, in the order of the history.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CommitList {
    lines: Vec<CommitLine>,
}

impl CommitList {
    /// Reads the output of `git log --format='%H %ae %ce'`: one commit per line, three words. A line of another shape makes the whole list
    /// `None` (a list that cannot be read is never a clean history).
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        let mut lines = Vec::new();
        for line in text.lines().filter(|line| !line.trim().is_empty()) {
            let mut words = line.split_whitespace();
            let (hash, author, committer) = (words.next()?, words.next()?, words.next()?);
            let is_hash = hash.len() == 40 && hash.bytes().all(|byte| byte.is_ascii_hexdigit());
            if words.next().is_some() || !is_hash {
                return None;
            }
            lines.push(CommitLine {
                hash: hash.to_ascii_lowercase(),
                author: author.to_owned(),
                committer: committer.to_owned(),
            });
        }
        Some(Self { lines })
    }

    /// The commits.
    #[must_use]
    pub fn lines(&self) -> &[CommitLine] {
        &self.lines
    }
}
