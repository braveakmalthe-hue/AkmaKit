use std::io;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::detection::fs::{EntryKind, FileSystem};
use crate::detection::issue::DetectionIssue;

/// Read-only access to environment variables and PATH entries.
pub trait Environment: Send + Sync {
    fn var(&self, key: &str) -> Option<String>;
    fn path_entries(&self) -> Vec<PathBuf>;
}

/// The real process environment.
#[derive(Debug, Default, Clone, Copy)]
pub struct SystemEnvironment;

impl Environment for SystemEnvironment {
    fn var(&self, key: &str) -> Option<String> {
        std::env::var_os(key).and_then(|value| {
            let value = value.to_string_lossy();
            let trimmed = value.trim();
            if trimmed.is_empty() {
                None
            } else {
                Some(trimmed.to_string())
            }
        })
    }

    fn path_entries(&self) -> Vec<PathBuf> {
        std::env::var_os("PATH")
            .map(|value| std::env::split_paths(&value).collect())
            .unwrap_or_default()
    }
}

/// The detected state of an environment variable AkmaKit cares about.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum EnvironmentVariableStatus {
    Set,
    Missing,
    Invalid,
}

/// A whitelisted environment variable reported to the frontend.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EnvironmentVariable {
    pub name: String,
    pub value: Option<String>,
    pub status: EnvironmentVariableStatus,
    pub note: Option<String>,
}

/// Summary of PATH without exposing unrelated entries or values.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PathInfo {
    pub entry_count: usize,
    pub empty_entries: usize,
    pub duplicate_entries: usize,
    pub has_java: bool,
    pub has_adb: bool,
    pub has_fastboot: bool,
}

/// Relevant environment configuration. Only toolchain paths are exposed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EnvironmentInfo {
    pub variables: Vec<EnvironmentVariable>,
    pub path: PathInfo,
    pub issues: Vec<DetectionIssue>,
}

const RELEVANT_VARIABLES: [&str; 3] = ["JAVA_HOME", "ANDROID_HOME", "ANDROID_SDK_ROOT"];

fn inspect_path_variable(
    fs: &dyn FileSystem,
    env: &dyn Environment,
    name: &str,
) -> EnvironmentVariable {
    let Some(value) = env.var(name) else {
        return EnvironmentVariable {
            name: name.to_string(),
            value: None,
            status: EnvironmentVariableStatus::Missing,
            note: None,
        };
    };

    match fs.entry_kind(Path::new(&value)) {
        Ok(Some(EntryKind::Directory)) => EnvironmentVariable {
            name: name.to_string(),
            value: Some(value),
            status: EnvironmentVariableStatus::Set,
            note: None,
        },
        Ok(Some(_)) => EnvironmentVariable {
            name: name.to_string(),
            value: Some(value),
            status: EnvironmentVariableStatus::Invalid,
            note: Some("Path is not a directory.".to_string()),
        },
        Ok(None) => EnvironmentVariable {
            name: name.to_string(),
            value: Some(value),
            status: EnvironmentVariableStatus::Invalid,
            note: Some("Directory does not exist.".to_string()),
        },
        Err(error) if error.kind() == io::ErrorKind::PermissionDenied => EnvironmentVariable {
            name: name.to_string(),
            value: Some(value),
            status: EnvironmentVariableStatus::Invalid,
            note: Some("Directory is not accessible.".to_string()),
        },
        Err(error) => EnvironmentVariable {
            name: name.to_string(),
            value: Some(value),
            status: EnvironmentVariableStatus::Invalid,
            note: Some(format!("Directory could not be inspected: {error}")),
        },
    }
}

fn path_info(fs: &dyn FileSystem, env: &dyn Environment, is_windows: bool) -> PathInfo {
    let entries = env.path_entries();
    let empty_entries = entries
        .iter()
        .filter(|entry| entry.as_os_str().is_empty())
        .count();
    let mut seen = std::collections::BTreeSet::new();
    let mut duplicate_entries = 0;
    for entry in &entries {
        if !seen.insert(entry.clone()) {
            duplicate_entries += 1;
        }
    }

    let contains = |base: &str| {
        let executable = if is_windows {
            format!("{base}.exe")
        } else {
            base.to_string()
        };
        entries.iter().any(|directory| {
            matches!(
                fs.entry_kind(&directory.join(&executable)),
                Ok(Some(EntryKind::File))
            )
        })
    };

    PathInfo {
        entry_count: entries.len(),
        empty_entries,
        duplicate_entries,
        has_java: contains("java"),
        has_adb: contains("adb"),
        has_fastboot: contains("fastboot"),
    }
}

/// Detect relevant environment variables and summarize PATH safely.
pub fn detect(fs: &dyn FileSystem, env: &dyn Environment, is_windows: bool) -> EnvironmentInfo {
    let variables: Vec<EnvironmentVariable> = RELEVANT_VARIABLES
        .iter()
        .map(|name| inspect_path_variable(fs, env, name))
        .collect();

    let mut issues = Vec::new();
    let android_home = env.var("ANDROID_HOME");
    let android_sdk_root = env.var("ANDROID_SDK_ROOT");

    match (&android_home, &android_sdk_root) {
        (Some(home), Some(root)) if home != root => issues.push(DetectionIssue::warning(
            "ANDROID_HOME and ANDROID_SDK_ROOT point to different locations. ANDROID_HOME is the primary variable.",
        )),
        (None, Some(_)) => issues.push(DetectionIssue::info(
            "ANDROID_SDK_ROOT is recognized for compatibility, but it is deprecated. Use ANDROID_HOME for new configuration.",
        )),
        _ => {}
    }

    EnvironmentInfo {
        variables,
        path: path_info(fs, env, is_windows),
        issues,
    }
}

#[cfg(test)]
pub use mock::MockEnvironment;

#[cfg(test)]
mod mock {
    use std::collections::BTreeMap;
    use std::path::PathBuf;

    use super::Environment;

    /// In-memory environment for deterministic detection tests.
    #[derive(Debug, Default, Clone)]
    pub struct MockEnvironment {
        vars: BTreeMap<String, String>,
        path_entries: Vec<PathBuf>,
    }

    impl MockEnvironment {
        pub fn new() -> Self {
            Self::default()
        }

        pub fn with_var(mut self, key: &str, value: &str) -> Self {
            self.vars.insert(key.to_string(), value.to_string());
            self
        }

        pub fn with_path(mut self, entries: Vec<PathBuf>) -> Self {
            self.path_entries = entries;
            self
        }
    }

    impl Environment for MockEnvironment {
        fn var(&self, key: &str) -> Option<String> {
            self.vars
                .get(key)
                .cloned()
                .filter(|value| !value.trim().is_empty())
        }

        fn path_entries(&self) -> Vec<PathBuf> {
            self.path_entries.clone()
        }
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::{detect, EnvironmentVariableStatus};
    use crate::detection::environment::MockEnvironment;
    use crate::detection::fs::MockFileSystem;

    #[test]
    fn reports_set_missing_and_invalid_path_variables() {
        let fs = MockFileSystem::new()
            .with_dir("/opt/jdk")
            .with_file("/opt/sdk-file", "not a directory")
            .with_error("/root-only/sdk", std::io::ErrorKind::PermissionDenied);
        let env = MockEnvironment::new()
            .with_var("JAVA_HOME", "/opt/jdk")
            .with_var("ANDROID_HOME", "/root-only/sdk");

        let info = detect(&fs, &env, false);

        assert_eq!(info.variables.len(), 3);
        assert_eq!(info.variables[0].name, "JAVA_HOME");
        assert_eq!(info.variables[0].status, EnvironmentVariableStatus::Set);
        assert_eq!(info.variables[0].value.as_deref(), Some("/opt/jdk"));
        assert_eq!(info.variables[1].name, "ANDROID_HOME");
        assert_eq!(info.variables[1].status, EnvironmentVariableStatus::Invalid);
        assert_eq!(
            info.variables[1].note.as_deref(),
            Some("Directory is not accessible.")
        );
        assert_eq!(info.variables[2].name, "ANDROID_SDK_ROOT");
        assert_eq!(info.variables[2].status, EnvironmentVariableStatus::Missing);
        assert_eq!(info.variables[2].value, None);

        let file_env = MockEnvironment::new().with_var("JAVA_HOME", "/opt/sdk-file");
        let file_info = detect(&fs, &file_env, false);
        assert_eq!(
            file_info.variables[0].status,
            EnvironmentVariableStatus::Invalid
        );
        assert_eq!(
            file_info.variables[0].note.as_deref(),
            Some("Path is not a directory.")
        );

        let missing_env = MockEnvironment::new().with_var("JAVA_HOME", "/missing");
        let missing_info = detect(&fs, &missing_env, false);
        assert_eq!(
            missing_info.variables[0].status,
            EnvironmentVariableStatus::Invalid
        );
        assert_eq!(
            missing_info.variables[0].note.as_deref(),
            Some("Directory does not exist.")
        );
    }

    #[test]
    fn warns_about_conflicting_android_variables() {
        let fs = MockFileSystem::new()
            .with_dir("/opt/home")
            .with_dir("/opt/root");
        let env = MockEnvironment::new()
            .with_var("ANDROID_HOME", "/opt/home")
            .with_var("ANDROID_SDK_ROOT", "/opt/root");

        let info = detect(&fs, &env, false);

        assert_eq!(info.issues.len(), 1);
        assert!(info.issues[0].message.contains("different locations"));
    }

    #[test]
    fn notes_deprecated_android_sdk_root_compatibility() {
        let fs = MockFileSystem::new().with_dir("/opt/root");
        let env = MockEnvironment::new().with_var("ANDROID_SDK_ROOT", "/opt/root");

        let info = detect(&fs, &env, false);

        assert_eq!(info.issues.len(), 1);
        assert!(info.issues[0].message.contains("deprecated"));
    }

    #[test]
    fn does_not_expose_unrelated_environment_values() {
        let fs = MockFileSystem::new();
        let env = MockEnvironment::new()
            .with_var("JAVA_HOME", "/opt/jdk")
            .with_var("AWS_SECRET_ACCESS_KEY", "super-secret-value");

        let info = detect(&fs, &env, false);
        let serialized = serde_json::to_string(&info).expect("environment info should serialize");

        assert_eq!(info.variables.len(), 3);
        assert!(info.variables.iter().all(|variable| matches!(
            variable.name.as_str(),
            "JAVA_HOME" | "ANDROID_HOME" | "ANDROID_SDK_ROOT"
        )));
        assert!(!serialized.contains("super-secret-value"));
        assert!(!serialized.contains("AWS_SECRET_ACCESS_KEY"));
    }

    #[test]
    fn summarizes_path_entries_without_exposing_them() {
        let fs = MockFileSystem::new()
            .with_file("/usr/bin/java", "")
            .with_file("/usr/bin/adb", "")
            .with_file("/opt/tools/fastboot", "");
        let env = MockEnvironment::new().with_path(vec![
            PathBuf::from("/usr/bin"),
            PathBuf::from(""),
            PathBuf::from("/opt/tools"),
            PathBuf::from("/usr/bin"),
            PathBuf::from(""),
        ]);

        let info = detect(&fs, &env, false);

        assert_eq!(info.path.entry_count, 5);
        assert_eq!(info.path.empty_entries, 2);
        assert_eq!(info.path.duplicate_entries, 2);
        assert!(info.path.has_java);
        assert!(info.path.has_adb);
        assert!(info.path.has_fastboot);

        let serialized = serde_json::to_string(&info).expect("environment info should serialize");
        assert!(!serialized.contains("/opt/tools"));
    }

    #[test]
    fn uses_exe_suffix_on_windows() {
        let fs = MockFileSystem::new()
            .with_file("C:/Android/platform-tools/adb.exe", "")
            .with_file("C:/Android/platform-tools/fastboot.exe", "");
        let env =
            MockEnvironment::new().with_path(vec![PathBuf::from("C:/Android/platform-tools")]);

        let info = detect(&fs, &env, true);

        assert!(info.path.has_adb);
        assert!(info.path.has_fastboot);
        assert!(!info.path.has_java);
    }
}
