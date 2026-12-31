//! The frozen folders of a checkout, read from the disk: `locks/<name>.sha256` and the files of the locked folder.
//!
//! Pattern: Host reader (reads the disk, the value stays pure) – every lock is read with the rule of `FrozenLock`, a locked folder is listed
//! (a link inside makes the folder not frozen) and hashed with `folder_hash`; a lock that cannot be read, whose folder is missing or leaves the checkout
//! freezes nothing.

use std::fs;
use std::io;
use std::path::Path;

use fs_operator_code::{FrozenFolders, FrozenLock, folder_hash};

/// The most files of one locked folder that are read.
const MAX_FILES: usize = 20_000;

fn list(base: &Path, folder: &Path, out: &mut Vec<(String, Vec<u8>)>) -> io::Result<()> {
    let mut entries: Vec<_> = fs::read_dir(folder)?.flatten().collect();
    entries.sort_by_key(fs::DirEntry::file_name);
    for entry in entries {
        let kind = entry.file_type()?;
        // a link inside a locked folder cannot be hashed by what it points to: the folder is not frozen (the hash covers regular files only)
        if kind.is_symlink() {
            return Err(io::Error::other("a link in a locked folder"));
        }
        if kind.is_dir() {
            list(base, &entry.path(), out)?;
        } else if kind.is_file() {
            if out.len() >= MAX_FILES {
                return Err(io::Error::other("too many files in a locked folder"));
            }
            let path = entry.path();
            let relative = path.strip_prefix(base).map_err(io::Error::other)?;
            out.push((
                relative.to_string_lossy().replace('\\', "/"),
                fs::read(&path)?,
            ));
        }
    }
    Ok(())
}

fn hash_of(root: &Path, folder: &str) -> Option<String> {
    let path = root.join(folder);
    // a locked folder that is a link, or whose real place is outside the checkout, is no frozen folder
    if fs::symlink_metadata(&path).ok()?.file_type().is_symlink() {
        return None;
    }
    if !path
        .canonicalize()
        .ok()?
        .starts_with(root.canonicalize().ok()?)
    {
        return None;
    }
    let mut files = Vec::new();
    list(&path, &path, &mut files).ok()?;
    Some(folder_hash(&files))
}

/// What the `locks` folder of a checkout says.
#[derive(Clone, Debug, Default)]
pub struct FrozenRead {
    /// The folders that are frozen now.
    pub folders: FrozenFolders,
    /// The lock files that were refused: the path (`locks/<name>.sha256`) and the code of the refusal.
    pub refused: Vec<(String, String)>,
}

/// The locks of `root/locks/*.sha256` whose folder still has the locked hash, and the locks that are refused (a lock that cannot be
/// understood is a red line of the report, never a lock that silently freezes nothing). No `locks` folder is no frozen folder.
#[must_use]
pub fn read_frozen(root: &Path) -> FrozenRead {
    let mut locks = Vec::new();
    let mut refused = Vec::new();
    if let Ok(entries) = fs::read_dir(root.join("locks")) {
        let mut names: Vec<_> = entries.flatten().map(|entry| entry.path()).collect();
        names.sort();
        for path in names {
            let Some(name) = path
                .file_name()
                .and_then(|name| name.to_str())
                .and_then(|name| name.strip_suffix(".sha256"))
            else {
                continue;
            };
            let place = format!("locks/{name}.sha256");
            match fs::read_to_string(&path) {
                Ok(text) => match FrozenLock::parse(name, &text) {
                    Ok(lock) => locks.push(lock),
                    Err(code) => refused.push((place, code.to_owned())),
                },
                Err(_) => refused.push((place, "unreadable".to_owned())),
            }
        }
    }
    FrozenRead {
        folders: FrozenFolders::verified(&locks, |folder| hash_of(root, folder)),
        refused,
    }
}
