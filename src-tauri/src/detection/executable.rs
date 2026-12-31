use std::path::{Path, PathBuf};

use crate::detection::fs::{EntryKind, FileSystem};

/// Find the first readable executable file with this name in a PATH-style list.
/// Empty entries are ignored instead of being treated as the current directory.
pub fn find_in_path(
    fs: &dyn FileSystem,
    entries: &[PathBuf],
    executable_name: &str,
) -> Option<PathBuf> {
    entries
        .iter()
        .filter(|entry| !entry.as_os_str().is_empty())
        .map(|entry| entry.join(executable_name))
        .find(|candidate| is_file(fs, candidate))
}

pub fn is_file(fs: &dyn FileSystem, path: &Path) -> bool {
    matches!(fs.entry_kind(path), Ok(Some(EntryKind::File)))
}

pub fn is_directory(fs: &dyn FileSystem, path: &Path) -> bool {
    matches!(fs.entry_kind(path), Ok(Some(EntryKind::Directory)))
}
