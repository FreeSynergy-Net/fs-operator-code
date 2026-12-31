//! The frozen folders of a checkout: a folder with a lock file `locks/<folder name>.sha256` whose hash is still the hash of the folder. The
//! rule `pattern-line` is not asked of a `.rs` file below such a folder (and no other rule is skipped).
//!
//! Pattern: Value object over data handed in – the host lists the files of a folder (path, bytes) and the text of the lock files; this
//! reads the lock, hashes the listing the way `tools/hash-folder.sh` does and says whether a path is covered. It never reads a file.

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
    /// Reads the lock file `locks/<name>.sha256` (`name` = the file name without `.sha256`): the lines `folder: <folder>` and
    /// `sha256: <64 lower case hex digits>`; a line that starts with `#` and an empty line are comments, EVERY other line is refused (a lock
    /// that still says `ordner:` is a refusal, never a lock that silently freezes nothing).
    ///
    /// # Errors
    /// The code of the refusal: `line-unknown`, `folder-missing`, `folder-bad` (absolute, leaves the repo, empty part), `name-mismatch` (the
    /// last part of the folder is not `name`), `hash-missing`, `hash-bad` (not 64 lower case hex digits).
    pub fn parse(name: &str, text: &str) -> Result<Self, &'static str> {
        let (mut folder, mut sha256) = (None, None);
        for line in text.lines().map(str::trim_end) {
            if line.trim().is_empty() || line.starts_with('#') {
                continue;
            }
            match line.split_once(':') {
                Some(("folder", rest)) => folder = Some(rest.trim().to_owned()),
                Some(("sha256", rest)) => sha256 = Some(rest.trim().to_owned()),
                _ => return Err("line-unknown"),
            }
        }
        let raw = folder.ok_or("folder-missing")?;
        let folder = raw.trim_end_matches('/').to_owned();
        let bad_part = folder
            .split('/')
            .any(|part| part.is_empty() || part == "..");
        if raw.starts_with('/') || folder.is_empty() || bad_part {
            return Err("folder-bad");
        }
        if folder.rsplit('/').next() != Some(name) {
            return Err("name-mismatch");
        }
        let sha256 = sha256.ok_or("hash-missing")?;
        let hex = sha256.len() == 64
            && sha256
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b));
        if !hex {
            return Err("hash-bad");
        }
        Ok(Self { folder, sha256 })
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
