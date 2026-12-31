use std::ffi::OsString;
use std::fs::{self, File, OpenOptions};
use std::io::Write;
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::core::error::{AppError, AppResult};

static UNIQUE_COUNTER: AtomicU64 = AtomicU64::new(0);

fn unique_suffix() -> String {
    let counter = UNIQUE_COUNTER.fetch_add(1, Ordering::Relaxed);
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_nanos())
        .unwrap_or(0);
    format!("{}-{}-{}", std::process::id(), counter, nanos)
}

fn destination_exists_error(destination: &Path) -> AppError {
    AppError::filesystem(
        "destination_exists",
        format!(
            "Destination already exists and will not be overwritten: {}",
            destination.display()
        ),
    )
}

fn validate_temp_prefix(prefix: &str) -> AppResult<()> {
    if prefix.is_empty()
        || prefix.len() > 32
        || !prefix.chars().all(|character| {
            character.is_ascii_alphanumeric() || character == '-' || character == '_'
        })
    {
        return Err(AppError::validation(
            "invalid_temp_prefix",
            "Temporary directory prefix must contain only letters, digits, hyphens, or underscores.",
        ));
    }
    Ok(())
}

/// Validate a relative path and reject traversal, absolute, or non-portable components.
pub fn sanitize_relative_path(relative: &str) -> AppResult<PathBuf> {
    if relative.trim().is_empty() {
        return Err(AppError::validation(
            "invalid_relative_path",
            "Relative path must not be empty.",
        ));
    }
    if relative.contains('\0') || relative.contains('\\') || relative.contains(':') {
        return Err(AppError::validation(
            "path_traversal",
            "Relative path contains unsupported or non-portable characters.",
        ));
    }

    let mut cleaned = PathBuf::new();
    for component in Path::new(relative).components() {
        match component {
            Component::Normal(part) => cleaned.push(part),
            Component::CurDir => {}
            Component::ParentDir | Component::RootDir | Component::Prefix(_) => {
                return Err(AppError::validation(
                    "path_traversal",
                    "Relative path contains a parent, root, or prefix component and is not allowed.",
                ));
            }
        }
    }

    if cleaned.as_os_str().is_empty() {
        return Err(AppError::validation(
            "invalid_relative_path",
            "Relative path does not name a file or directory.",
        ));
    }
    Ok(cleaned)
}

fn canonicalize_with_missing_tail(path: &Path) -> std::io::Result<PathBuf> {
    let mut existing = path.to_path_buf();
    let mut tail: Vec<OsString> = Vec::new();

    loop {
        match fs::canonicalize(&existing) {
            Ok(canonical) => {
                let mut result = canonical;
                for part in tail.iter().rev() {
                    result.push(part);
                }
                return Ok(result);
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                let Some(name) = existing.file_name().map(|name| name.to_os_string()) else {
                    return Err(error);
                };
                tail.push(name);
                if !existing.pop() {
                    return Err(error);
                }
            }
            Err(error) => return Err(error),
        }
    }
}

/// Verify that a candidate path stays inside a base directory, including symlink escapes.
pub fn ensure_within(base: &Path, candidate: &Path) -> AppResult<()> {
    if !candidate.starts_with(base) {
        return Err(AppError::validation(
            "path_traversal",
            "Resolved path is outside the base directory.",
        ));
    }

    if let Ok(canonical_base) = fs::canonicalize(base) {
        let canonical_candidate = canonicalize_with_missing_tail(candidate)
            .map_err(|error| AppError::from_io("Could not resolve target path", error))?;
        if !canonical_candidate.starts_with(&canonical_base) {
            return Err(AppError::validation(
                "path_traversal",
                "Resolved path escapes the base directory.",
            ));
        }
    }

    Ok(())
}

/// Join a validated relative path onto a base directory and verify it stays inside the base.
pub fn resolve_within(base: &Path, relative: &str) -> AppResult<PathBuf> {
    let cleaned = sanitize_relative_path(relative)?;
    let candidate = base.join(cleaned);
    ensure_within(base, &candidate)?;
    Ok(candidate)
}

pub fn ensure_directory(path: &Path) -> AppResult<()> {
    fs::create_dir_all(path).map_err(|error| {
        AppError::from_io(
            format!("Could not create directory {}", path.display()),
            error,
        )
    })
}

pub fn ensure_parent_directory(path: &Path) -> AppResult<()> {
    let parent = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .ok_or_else(|| {
            AppError::validation(
                "invalid_destination",
                "Destination path must include a parent directory.",
            )
        })?;
    ensure_directory(parent)
}

/// Place a staged file at its destination without overwriting an existing file.
///
/// The temporary file stays in the destination directory, so a hard link is used as an
/// atomic no-overwrite placement. A checked rename is used only when hard links are unsupported.
pub fn place_file_no_overwrite(staged: &Path, destination: &Path) -> AppResult<()> {
    if fs::symlink_metadata(destination).is_ok() {
        return Err(destination_exists_error(destination));
    }

    match fs::hard_link(staged, destination) {
        Ok(()) => {
            fs::remove_file(staged).map_err(|error| {
                AppError::from_io(
                    format!("Could not remove temporary file {}", staged.display()),
                    error,
                )
            })?;
            Ok(())
        }
        Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {
            Err(destination_exists_error(destination))
        }
        Err(error) if error.kind() == std::io::ErrorKind::Unsupported => {
            if fs::symlink_metadata(destination).is_ok() {
                return Err(destination_exists_error(destination));
            }
            fs::rename(staged, destination).map_err(|error| {
                AppError::from_io(
                    format!("Could not place file at {}", destination.display()),
                    error,
                )
            })
        }
        Err(error) => Err(AppError::from_io(
            format!("Could not place file at {}", destination.display()),
            error,
        )),
    }
}

/// Write bytes to a new file through a staged file and atomic placement.
pub fn atomic_write_new_file(destination: &Path, bytes: &[u8]) -> AppResult<()> {
    let mut staged = StagedFile::create(destination)?;
    staged.write_all(bytes)?;
    staged.commit()
}

/// A temporary file staged next to its destination.
///
/// Dropping an uncommitted staged file removes only that staged temporary file.
pub struct StagedFile {
    destination: PathBuf,
    path: PathBuf,
    file: Option<File>,
    committed: bool,
}

impl StagedFile {
    pub fn create(destination: impl AsRef<Path>) -> AppResult<Self> {
        let destination = destination.as_ref().to_path_buf();
        if destination.as_os_str().is_empty() {
            return Err(AppError::validation(
                "invalid_destination",
                "Destination path must not be empty.",
            ));
        }

        match fs::symlink_metadata(&destination) {
            Ok(_) => return Err(destination_exists_error(&destination)),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => {
                return Err(AppError::from_io(
                    format!("Could not check destination {}", destination.display()),
                    error,
                ));
            }
        }

        let parent = destination
            .parent()
            .filter(|parent| !parent.as_os_str().is_empty())
            .map(Path::to_path_buf)
            .ok_or_else(|| {
                AppError::validation(
                    "invalid_destination",
                    "Destination path must include a parent directory.",
                )
            })?;
        ensure_directory(&parent)?;

        for _ in 0..32 {
            let path = parent.join(format!(".akmakit-staged-{}", unique_suffix()));
            match OpenOptions::new().write(true).create_new(true).open(&path) {
                Ok(file) => {
                    return Ok(Self {
                        destination,
                        path,
                        file: Some(file),
                        committed: false,
                    });
                }
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(error) => {
                    return Err(AppError::from_io(
                        "Could not create staged temporary file",
                        error,
                    ));
                }
            }
        }

        Err(AppError::filesystem(
            "temp_file_failed",
            "Could not create a unique staged file.",
        ))
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn destination(&self) -> &Path {
        &self.destination
    }

    /// Take the file handle for async writing. The staged path remains managed for cleanup.
    pub fn take_file(&mut self) -> AppResult<File> {
        self.file
            .take()
            .ok_or_else(|| AppError::internal("Staged file handle is no longer available."))
    }

    pub fn write_all(&mut self, bytes: &[u8]) -> AppResult<()> {
        let file = self
            .file
            .as_mut()
            .ok_or_else(|| AppError::internal("Staged file handle is no longer available."))?;
        file.write_all(bytes)
            .map_err(|error| AppError::from_io("Could not write staged file", error))
    }

    /// Flush and place the staged file at its destination without overwriting anything.
    pub fn commit(mut self) -> AppResult<()> {
        if let Some(file) = self.file.take() {
            file.sync_all()
                .map_err(|error| AppError::from_io("Could not sync staged file", error))?;
            drop(file);
        }
        place_file_no_overwrite(&self.path, &self.destination)?;
        self.committed = true;
        Ok(())
    }
}

impl Drop for StagedFile {
    fn drop(&mut self) {
        if self.committed {
            return;
        }
        if let Some(file) = self.file.take() {
            drop(file);
        }
        let _ = fs::remove_file(&self.path);
    }
}

/// A temporary directory that removes only itself when dropped.
#[derive(Debug)]
pub struct ManagedTempDir {
    root: PathBuf,
    path: PathBuf,
    prefix: String,
}

impl ManagedTempDir {
    pub fn create(prefix: &str) -> AppResult<Self> {
        validate_temp_prefix(prefix)?;
        let root = std::env::temp_dir();
        fs::create_dir_all(&root)
            .map_err(|error| AppError::from_io("Could not prepare temporary directory", error))?;
        let root = fs::canonicalize(&root)
            .map_err(|error| AppError::from_io("Could not resolve temporary directory", error))?;

        for _ in 0..32 {
            let path = root.join(format!("akmakit-{prefix}-{}", unique_suffix()));
            match fs::create_dir(&path) {
                Ok(()) => {
                    return Ok(Self {
                        root,
                        path,
                        prefix: prefix.to_string(),
                    });
                }
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(error) => {
                    return Err(AppError::from_io(
                        "Could not create managed temporary directory",
                        error,
                    ));
                }
            }
        }

        Err(AppError::filesystem(
            "temp_dir_failed",
            "Could not create a unique temporary directory.",
        ))
    }

    pub fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for ManagedTempDir {
    fn drop(&mut self) {
        let Some(name) = self.path.file_name().and_then(|name| name.to_str()) else {
            return;
        };
        let expected_prefix = format!("akmakit-{}-", self.prefix);
        if !name.starts_with(&expected_prefix) {
            return;
        }
        if self.path.parent() != Some(self.root.as_path()) {
            return;
        }
        let _ = fs::remove_dir_all(&self.path);
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::PathBuf;

    use super::{
        atomic_write_new_file, ensure_within, resolve_within, sanitize_relative_path,
        ManagedTempDir, StagedFile,
    };
    use crate::core::error::ErrorCategory;

    fn list_names(directory: &std::path::Path) -> Vec<String> {
        let mut names: Vec<String> = fs::read_dir(directory)
            .expect("read dir")
            .map(|entry| {
                entry
                    .expect("entry")
                    .file_name()
                    .to_string_lossy()
                    .into_owned()
            })
            .collect();
        names.sort();
        names
    }

    #[test]
    fn rejects_path_traversal_and_absolute_paths() {
        assert_eq!(
            sanitize_relative_path("subdir/file.txt").expect("safe path"),
            PathBuf::from("subdir/file.txt")
        );
        assert_eq!(
            sanitize_relative_path("./subdir/file.txt").expect("clean path"),
            PathBuf::from("subdir/file.txt")
        );

        for bad in [
            "../escape",
            "subdir/../../escape",
            "/etc/passwd",
            "C:/Windows/System32",
            "subdir\\..\\escape",
            "",
            ".",
            "subdir/\0file",
        ] {
            let error = sanitize_relative_path(bad).expect_err("path should be rejected");
            assert_eq!(error.category(), ErrorCategory::Validation, "input: {bad}");
        }
    }

    #[test]
    fn resolves_paths_inside_a_base_directory() {
        let temp = ManagedTempDir::create("resolve").expect("temp dir");

        let resolved = resolve_within(temp.path(), "jdk/17/bin/java").expect("path resolves");
        assert!(resolved.starts_with(temp.path()));
        assert!(resolved.ends_with("jdk/17/bin/java"));

        let error = resolve_within(temp.path(), "../outside").expect_err("traversal must fail");
        assert_eq!(error.category(), ErrorCategory::Validation);
        assert_eq!(error.code(), "path_traversal");
    }

    #[test]
    fn prevents_symlink_escape() {
        let temp = ManagedTempDir::create("symlink").expect("temp dir");
        let outside = ManagedTempDir::create("symlink-outside").expect("outside temp dir");
        let link = temp.path().join("escape");

        #[cfg(unix)]
        {
            std::os::unix::fs::symlink(outside.path(), &link).expect("create symlink");
            let candidate = link.join("file.txt");
            let error = ensure_within(temp.path(), &candidate).expect_err("symlink escape");
            assert_eq!(error.code(), "path_traversal");
        }

        #[cfg(not(unix))]
        {
            let _ = (&link, outside.path());
        }
    }

    #[test]
    fn creates_files_atomically_without_overwrite() {
        let temp = ManagedTempDir::create("atomic").expect("temp dir");
        let destination = temp.path().join("artifact.bin");

        atomic_write_new_file(&destination, b"first").expect("write file");
        assert_eq!(fs::read(&destination).expect("read"), b"first");
        assert_eq!(list_names(temp.path()), vec!["artifact.bin".to_string()]);

        let error =
            atomic_write_new_file(&destination, b"second").expect_err("overwrite must fail");
        assert_eq!(error.category(), ErrorCategory::FileSystem);
        assert_eq!(error.code(), "destination_exists");
        assert_eq!(fs::read(&destination).expect("read"), b"first");
        assert_eq!(list_names(temp.path()), vec!["artifact.bin".to_string()]);
    }

    #[test]
    fn uncommitted_staged_file_is_cleaned_up() {
        let temp = ManagedTempDir::create("staged").expect("temp dir");
        let destination = temp.path().join("artifact.bin");

        {
            let mut staged = StagedFile::create(&destination).expect("create staged file");
            staged.write_all(b"partial").expect("write partial");
            assert!(staged.path().starts_with(temp.path()));
            assert_ne!(staged.path(), &destination);
        }

        assert!(!destination.exists());
        assert!(list_names(temp.path()).is_empty());
    }

    #[test]
    fn staged_file_commit_places_content_and_removes_temp() {
        let temp = ManagedTempDir::create("commit").expect("temp dir");
        let destination = temp.path().join("nested").join("artifact.bin");

        let mut staged = StagedFile::create(&destination).expect("create staged file");
        staged.write_all(b"complete").expect("write");
        staged.commit().expect("commit");

        assert_eq!(fs::read(&destination).expect("read"), b"complete");
        let nested = destination.parent().expect("parent");
        assert_eq!(list_names(nested), vec!["artifact.bin".to_string()]);
    }

    #[test]
    fn managed_temp_dir_cleans_up_only_itself() {
        let path = {
            let temp = ManagedTempDir::create("cleanup").expect("temp dir");
            fs::write(temp.path().join("file.txt"), "data").expect("write");
            assert!(temp.path().exists());
            temp.path().to_path_buf()
        };
        assert!(!path.exists());
    }

    #[test]
    fn rejects_invalid_temp_prefix() {
        for prefix in ["", "../bad", "has space", "a/b", "valid!"] {
            let error = ManagedTempDir::create(prefix).expect_err("prefix should be rejected");
            assert_eq!(error.category(), ErrorCategory::Validation);
        }
    }

    #[test]
    fn destination_parent_directories_are_created() {
        let temp = ManagedTempDir::create("parents").expect("temp dir");
        let destination = temp.path().join("a").join("b").join("c.txt");

        atomic_write_new_file(&destination, b"nested").expect("write nested file");
        assert_eq!(fs::read(&destination).expect("read"), b"nested");
    }
}
