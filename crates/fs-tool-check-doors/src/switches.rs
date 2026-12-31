//! Settings of a caller that would turn the gate off without a word: refused. (`CLIPPY_CONF_DIR` is forced from the command line instead.)
//!
//! Pattern: Guard clause – refuses a run that could be silently off.

use std::path::Path;

const WORDS: [&str; 3] = ["cap-lints", "CLIPPY_ARGS", "CLIPPY_CONF_DIR"];

fn walk(dir: &Path) -> Result<(), String> {
    let entries = std::fs::read_dir(dir).map_err(|why| format!("{}: {why}", dir.display()))?;
    for entry in entries {
        let entry = entry.map_err(|why| why.to_string())?;
        let name = entry.file_name();
        let path = entry.path();
        if !entry.file_type().map_err(|why| why.to_string())?.is_dir() {
            continue;
        }
        if name == ".cargo" {
            for file in ["config", "config.toml"] {
                let Ok(text) = std::fs::read_to_string(path.join(file)) else {
                    continue;
                };
                if let Some(word) = WORDS.into_iter().find(|word| text.contains(word)) {
                    return Err(format!(
                        "{}: names {word}, which can switch the gate off; remove it",
                        path.join(file).display()
                    ));
                }
            }
        } else if name != "target" && name != ".git" {
            walk(&path)?;
        }
    }
    Ok(())
}

/// Looks at the environment and at every cargo config of the repo.
///
/// # Errors
/// A switch was found.
pub fn refuse(root: &Path) -> Result<(), String> {
    for var in [
        "RUSTFLAGS",
        "CARGO_ENCODED_RUSTFLAGS",
        "CARGO_BUILD_RUSTFLAGS",
    ] {
        if std::env::var(var).is_ok_and(|value| value.contains("cap-lints")) {
            return Err(format!(
                "{var} contains cap-lints, which switches the gate off"
            ));
        }
    }
    walk(root)
}
