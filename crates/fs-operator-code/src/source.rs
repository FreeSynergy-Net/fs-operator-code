//! `SourceFile`: the input of every rule: the path inside the repository and the text.
//!
//! Pattern: Value object – plain data; the host reads the file, a rule never does.

/// A source file as the host read it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SourceFile {
    path: String,
    text: String,
}

impl SourceFile {
    /// The file at `path` (relative to the repository root, with `/`) with `text`.
    #[must_use]
    pub fn new(path: &str, text: &str) -> Self {
        Self {
            path: path.to_owned(),
            text: text.to_owned(),
        }
    }

    /// The path.
    #[must_use]
    pub fn path(&self) -> &str {
        &self.path
    }

    /// The text.
    #[must_use]
    pub fn text(&self) -> &str {
        &self.text
    }

    /// True when the path can be the place of a finding (a relative path, no `..`, no `:`, no backslash, no control character, at most
    /// `PATH_MAX` bytes). A rule refuses a file whose path is not (it cannot say where a finding is).
    #[must_use]
    pub fn has_valid_path(&self) -> bool {
        fs_object_finding::Position::new(1, 1)
            .and_then(|start| fs_object_finding::Place::new(&self.path, start, None))
            .is_ok()
    }

    /// The last part of the path.
    #[must_use]
    pub fn name(&self) -> &str {
        self.path.rsplit('/').next().unwrap_or(&self.path)
    }

    /// True for a Rust source file (`.rs`).
    #[must_use]
    pub fn is_rust(&self) -> bool {
        std::path::Path::new(self.name())
            .extension()
            .is_some_and(|extension| extension == "rs")
    }

    /// True for a generated file (a `generated/` folder or `*_capnp.rs`), which the rules leave alone.
    #[must_use]
    pub fn is_generated(&self) -> bool {
        format!("/{}", self.path).contains("/generated/") || self.name().ends_with("_capnp.rs")
    }

    /// True for a Rust file below a `src/` folder, not generated.
    #[must_use]
    pub fn is_crate_source(&self) -> bool {
        self.is_rust() && !self.is_generated() && format!("/{}", self.path).contains("/src/")
    }

    /// True for `lib.rs`, `mod.rs` and `main.rs`, which only declare and re-export.
    #[must_use]
    pub fn is_root_module(&self) -> bool {
        matches!(self.name(), "lib.rs" | "mod.rs" | "main.rs")
    }
}
