//! The frozen folders of a checkout: a folder with a lock file `locks/<folder name>.sha256` whose hash is still the hash of the folder. The
//! rule `pattern-line` is not asked of a `.rs` file below such a folder (and no other rule is skipped).
//!
//! Pattern: Value object over data handed in – the host lists the files of a folder (path, bytes) and the text of the lock files; this
//! reads the lock, hashes the listing the way `tools/hash-ordner.sh` does and says whether a path is covered. It never reads a file.

use sha2::{Digest, Sha256};

/// The hash of a folder listing: sha256 over `<relative path>\0<sha256 of the content>\n` per file, the files sorted by path bytes.
/// `files` are (path relative to the folder with `/`, content).
#[must_use]
pub fn folder_hash(files: &[(String, Vec<u8>)]) -> String {
    let mut rows: Vec<(&[u8], String)> = files
        .iter()
        .map(|(path, bytes)| (path.as_bytes(), hex(&Sha256::digest(bytes))))
        .collect();
    rows.sort();
    let mut outer = Sha256::new();
    for (path, inner) in rows {
        outer.update(path);
        outer.update([0]);
        outer.update(inner.as_bytes());
        outer.update(b"\n");
    }
    hex(&outer.finalize())
}

fn hex(bytes: &[u8]) -> String {
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        out.push(char::from(DIGITS[usize::from(byte >> 4)]));
        out.push(char::from(DIGITS[usize::from(byte & 15)]));
    }
    out
}

/// What a lock file says: the folder (repo-relative, `/`) and the hash it was frozen with.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FrozenLock {
    /// The folder, without a leading or trailing `/`.
    pub folder: String,
    /// The 64 hex digits the folder had when it was frozen.
    pub sha256: String,
}

impl FrozenLock {
    /// Reads the lock file `locks/<name>.sha256` (`name` = the file name without `.sha256`): the lines `ordner: <folder>` and
    /// `sha256: <hex>`, other lines are comments. `None` when the folder is missing, absolute (a leading `/`), leaves the repo (`..`), or its last part
    /// is not `name` (a lock for another name or path freezes nothing).
    #[must_use]
    pub fn read(name: &str, text: &str) -> Option<Self> {
        let value = |key: &str| {
            text.lines()
                .filter_map(|line| line.strip_prefix(key)?.strip_prefix(':'))
                .map(|rest| rest.trim().to_owned())
                .next_back()
        };
        let raw = value("ordner")?;
        // an absolute folder is no folder of the repo (the old script cut the slash and read it as a relative one; a lock must say it right)
        if raw.starts_with('/') {
            return None;
        }
        let folder = raw.trim_end_matches('/').to_owned();
        let sha256 = value("sha256")?;
        let bad_part = folder
            .split('/')
            .any(|part| part.is_empty() || part == "..");
        let named = folder.rsplit('/').next() == Some(name);
        (!folder.is_empty() && !bad_part && named).then_some(Self { folder, sha256 })
    }
}

/// The folders that are frozen right now.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FrozenFolders {
    folders: Vec<String>,
}

impl FrozenFolders {
    /// The frozen folders among `locks`: a lock counts when `hash_of(folder)` (the hash of the folder as it is now, `None` for a
    /// missing folder) equals the hash in the lock.
    #[must_use]
    pub fn verified(locks: &[FrozenLock], hash_of: impl Fn(&str) -> Option<String>) -> Self {
        let folders = locks
            .iter()
            .filter(|lock| hash_of(&lock.folder).is_some_and(|now| now == lock.sha256))
            .map(|lock| lock.folder.clone())
            .collect();
        Self { folders }
    }

    /// The file `path` (repo-relative, `/`) is below a frozen folder.
    #[must_use]
    pub fn covers(&self, path: &str) -> bool {
        self.folders.iter().any(|folder| {
            path.strip_prefix(folder.as_str())
                .is_some_and(|rest| rest.starts_with('/'))
        })
    }
}
