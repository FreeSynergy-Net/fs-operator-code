//! A list of ids from a plain text: one id per line, `#` starts a comment.
//!
//! Pattern: Plain reader – the lists of the licence data and the policy are data; the object readers of their modules replace this one.

/// The ids of `text`: trimmed lines that are not empty and not comments.
#[must_use]
pub fn read_ids(text: &str) -> Vec<String> {
    text.lines()
        .map(|line| line.split('#').next().unwrap_or("").trim())
        .filter(|line| !line.is_empty())
        .map(str::to_owned)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::read_ids;

    #[test]
    fn comments_blanks_and_spaces_are_dropped() {
        assert_eq!(
            read_ids("# a list\nMIT\n\n  Apache-2.0  # allowed\n"),
            ["MIT", "Apache-2.0"]
        );
    }
}
