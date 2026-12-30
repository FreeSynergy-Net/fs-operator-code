//! Reading a checkout: the files the rules read, with `/` paths relative to the root, in a fixed order.
//!
//! Pattern: Bounded reader – the folders `.git`, `target` and `node_modules` are not entered, a link is not followed, a file over
//! [`MAX_FILE_BYTES`] or that is not UTF-8 text is left out (and counted), and the walk stops at [`MAX_FILES`].

use std::fs;
use std::io;
use std::path::Path;

use fs_operator_code::SourceFile;

/// The largest file read, in bytes.
pub const MAX_FILE_BYTES: u64 = 1_048_576;
/// The most files read from one checkout.
pub const MAX_FILES: usize = 50_000;

const SKIPPED: [&str; 3] = [".git", "target", "node_modules"];

/// What a walk found.
#[derive(Debug, Default)]
pub struct Checkout {
    /// The files read.
    pub files: Vec<SourceFile>,
    /// How many files were left out (too large, not text, or past the bound).
    pub left_out: usize,
}

fn walk(root: &Path, folder: &Path, all: bool, out: &mut Checkout) -> io::Result<()> {
    let mut entries: Vec<_> = fs::read_dir(folder)?.flatten().collect();
    entries.sort_by_key(fs::DirEntry::file_name);
    for entry in entries {
        let kind = entry.file_type()?;
        let path = entry.path();
        if kind.is_symlink() {
            continue;
        }
        if kind.is_dir() {
            if !SKIPPED.iter().any(|skipped| entry.file_name() == *skipped) {
                walk(root, &path, all, out)?;
            }
            continue;
        }
        let name = entry.file_name().to_string_lossy().into_owned();
        let is_rust = path
            .extension()
            .is_some_and(|extension| extension.eq_ignore_ascii_case("rs"));
        let in_cargo_folder = path
            .parent()
            .and_then(Path::file_name)
            .is_some_and(|folder| folder == ".cargo");
        let is_config = in_cargo_folder && (name == "config.toml" || name == "config");
        let wanted = all || is_rust || is_config || name == "Cargo.toml" || name == "Cargo.lock";
        if !wanted {
            continue;
        }
        if out.files.len() >= MAX_FILES || entry.metadata()?.len() > MAX_FILE_BYTES {
            out.left_out += 1;
            continue;
        }
        let Ok(text) = fs::read_to_string(&path) else {
            out.left_out += 1;
            continue;
        };
        let Ok(relative) = path.strip_prefix(root) else {
            continue;
        };
        out.files.push(SourceFile::new(
            &relative.to_string_lossy().replace('\\', "/"),
            &text,
        ));
    }
    Ok(())
}

/// Reads the checkout at `root`: Rust sources, `Cargo.toml` and `Cargo.lock`, or EVERY file with `all` (a program repository, whose rule
/// has an opinion on every file).
///
/// # Errors
/// The io error of a folder that cannot be read.
pub fn read_checkout(root: &Path, all: bool) -> io::Result<Checkout> {
    let mut out = Checkout::default();
    walk(root, root, all, &mut out)?;
    Ok(out)
}
