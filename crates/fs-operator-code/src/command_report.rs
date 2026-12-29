//! `CommandReport`: the input of the checks over a tool run: what a build tool said, as the host captured it.
//!
//! Pattern: Value object – plain data; the host runs the command (`cargo fmt --check`, `cargo clippy --message-format=json`,
//! `cargo test`) and hands over the text, a check never starts a process.

/// What a command said and how it ended.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CommandReport {
    root: String,
    succeeded: bool,
    stdout: String,
    stderr: String,
}

impl CommandReport {
    /// The report of a run in the checkout `root` (the absolute folder the paths of the output start with); `succeeded` is the end of the
    /// command without a failure code.
    #[must_use]
    pub fn new(root: &str, succeeded: bool, stdout: &str, stderr: &str) -> Self {
        Self {
            root: root.replace('\\', "/").trim_end_matches('/').to_owned(),
            succeeded,
            stdout: stdout.to_owned(),
            stderr: stderr.to_owned(),
        }
    }

    /// The command ended without a failure code.
    #[must_use]
    pub fn succeeded(&self) -> bool {
        self.succeeded
    }

    /// What the command wrote to its output.
    #[must_use]
    pub fn stdout(&self) -> &str {
        &self.stdout
    }

    /// What the command wrote to its error output.
    #[must_use]
    pub fn stderr(&self) -> &str {
        &self.stderr
    }

    /// The path `raw` of the output as a path inside the checkout (with `/`): a path below the root loses the root, a path that is
    /// already relative stays, an absolute path outside the root and any path with a `..` segment is `None` (it names no place of the checkout).
    #[must_use]
    pub fn inside(&self, raw: &str) -> Option<String> {
        let path = raw.replace('\\', "/");
        let path = path.strip_prefix("./").unwrap_or(&path);
        // a `..` anywhere leaves the checkout (or hides where a path goes): never a place
        if path.split('/').any(|part| part == "..") {
            return None;
        }
        if let Some(rest) = path.strip_prefix(&format!("{}/", self.root)) {
            return Some(rest.to_owned());
        }
        let absolute = path.starts_with('/') || path.as_bytes().get(1) == Some(&b':');
        (!absolute).then(|| path.to_owned())
    }
}
