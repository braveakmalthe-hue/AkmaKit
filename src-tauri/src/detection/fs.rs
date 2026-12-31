use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// The kind of filesystem entry used by detection.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EntryKind {
    File,
    Directory,
    Other,
}

/// Read-only filesystem access. Detection never writes through this interface.
pub trait FileSystem: Send + Sync {
    fn read_to_string(&self, path: &Path) -> io::Result<String>;
    fn read_dir_names(&self, path: &Path) -> io::Result<Vec<String>>;
    /// Return `Ok(None)` when the path does not exist, and preserve permission errors.
    fn entry_kind(&self, path: &Path) -> io::Result<Option<EntryKind>>;
    fn canonicalize(&self, path: &Path) -> io::Result<PathBuf>;
}

/// The real filesystem, used outside tests.
#[derive(Debug, Default, Clone, Copy)]
pub struct SystemFileSystem;

impl FileSystem for SystemFileSystem {
    fn read_to_string(&self, path: &Path) -> io::Result<String> {
        fs::read_to_string(path)
    }

    fn read_dir_names(&self, path: &Path) -> io::Result<Vec<String>> {
        let mut names = Vec::new();
        for entry in fs::read_dir(path)? {
            let entry = entry?;
            names.push(entry.file_name().to_string_lossy().into_owned());
        }
        names.sort();
        Ok(names)
    }

    fn entry_kind(&self, path: &Path) -> io::Result<Option<EntryKind>> {
        match fs::metadata(path) {
            Ok(metadata) => {
                let kind = if metadata.is_dir() {
                    EntryKind::Directory
                } else if metadata.is_file() {
                    EntryKind::File
                } else {
                    EntryKind::Other
                };
                Ok(Some(kind))
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(error) => Err(error),
        }
    }

    fn canonicalize(&self, path: &Path) -> io::Result<PathBuf> {
        fs::canonicalize(path)
    }
}

#[cfg(test)]
pub use mock::MockFileSystem;

#[cfg(test)]
mod mock {
    use std::collections::{BTreeMap, BTreeSet};
    use std::io;
    use std::path::{Path, PathBuf};

    use super::{EntryKind, FileSystem};

    /// In-memory filesystem for deterministic detection tests.
    #[derive(Debug, Default, Clone)]
    pub struct MockFileSystem {
        files: BTreeMap<PathBuf, String>,
        dirs: BTreeSet<PathBuf>,
        errors: BTreeMap<PathBuf, io::ErrorKind>,
    }

    impl MockFileSystem {
        pub fn new() -> Self {
            Self::default()
        }

        pub fn with_file(mut self, path: impl AsRef<Path>, content: impl Into<String>) -> Self {
            let path = path.as_ref().to_path_buf();
            self.files.insert(path.clone(), content.into());
            let mut parent = path.parent();
            while let Some(dir) = parent {
                if !self.dirs.insert(dir.to_path_buf()) {
                    break;
                }
                parent = dir.parent();
            }
            self
        }

        pub fn with_dir(mut self, path: impl AsRef<Path>) -> Self {
            let path = path.as_ref().to_path_buf();
            self.dirs.insert(path.clone());
            let mut parent = path.parent();
            while let Some(dir) = parent {
                if !self.dirs.insert(dir.to_path_buf()) {
                    break;
                }
                parent = dir.parent();
            }
            self
        }

        pub fn with_error(mut self, path: impl AsRef<Path>, kind: io::ErrorKind) -> Self {
            self.errors.insert(path.as_ref().to_path_buf(), kind);
            self
        }

        fn injected_error(&self, path: &Path) -> Option<io::Error> {
            if let Some(kind) = self.errors.get(path) {
                return Some(io::Error::new(
                    *kind,
                    format!("injected error for {}", path.display()),
                ));
            }
            for (error_path, kind) in &self.errors {
                if path.starts_with(error_path) && path != error_path {
                    return Some(io::Error::new(
                        *kind,
                        format!("injected error for {}", path.display()),
                    ));
                }
            }
            None
        }
    }

    impl FileSystem for MockFileSystem {
        fn read_to_string(&self, path: &Path) -> io::Result<String> {
            if let Some(error) = self.injected_error(path) {
                return Err(error);
            }
            self.files
                .get(path)
                .cloned()
                .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "file not found"))
        }

        fn read_dir_names(&self, path: &Path) -> io::Result<Vec<String>> {
            if let Some(error) = self.injected_error(path) {
                return Err(error);
            }
            if self.files.contains_key(path) {
                return Err(io::Error::new(
                    io::ErrorKind::NotADirectory,
                    "not a directory",
                ));
            }
            if !self.dirs.contains(path) {
                return Err(io::Error::new(
                    io::ErrorKind::NotFound,
                    "directory not found",
                ));
            }
            let mut names = BTreeSet::new();
            for entry in self.files.keys().chain(self.dirs.iter()) {
                if entry != path && entry.parent() == Some(path) {
                    if let Some(name) = entry.file_name() {
                        names.insert(name.to_string_lossy().into_owned());
                    }
                }
            }
            Ok(names.into_iter().collect())
        }

        fn entry_kind(&self, path: &Path) -> io::Result<Option<EntryKind>> {
            if let Some(error) = self.injected_error(path) {
                return Err(error);
            }
            if self.dirs.contains(path) {
                return Ok(Some(EntryKind::Directory));
            }
            if self.files.contains_key(path) {
                return Ok(Some(EntryKind::File));
            }
            Ok(None)
        }

        fn canonicalize(&self, path: &Path) -> io::Result<PathBuf> {
            if let Some(error) = self.injected_error(path) {
                return Err(error);
            }
            Ok(path.to_path_buf())
        }
    }
}
