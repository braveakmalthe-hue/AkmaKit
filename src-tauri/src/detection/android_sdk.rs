use std::io;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::detection::environment::Environment;
use crate::detection::executable::{is_directory, is_file};
use crate::detection::fs::{EntryKind, FileSystem};
use crate::detection::issue::DetectionIssue;
use crate::detection::operating_system::{OperatingSystemFamily, Platform};

/// The state of one candidate Android SDK path.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SdkPathStatus {
    Valid,
    Missing,
    NotADirectory,
    Inaccessible,
}

/// One Android SDK location and its inspected contents.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AndroidSdkLocation {
    pub path: String,
    pub sources: Vec<String>,
    pub status: SdkPathStatus,
    pub platform_tools: bool,
    pub adb: bool,
    pub cmdline_tools: bool,
    pub platforms: Vec<String>,
    pub build_tools: Vec<String>,
    pub issue: Option<String>,
}

/// Android SDK environment and locations. Detection is read-only.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AndroidSdkDetection {
    pub android_home: Option<String>,
    pub android_sdk_root: Option<String>,
    pub locations: Vec<AndroidSdkLocation>,
    pub issues: Vec<DetectionIssue>,
}

struct Candidate {
    key: String,
    path: String,
    sources: Vec<String>,
}

fn normalize_key(path: &str) -> String {
    path.trim_end_matches(['/', '\\']).to_string()
}

fn push_candidate(fs: &dyn FileSystem, candidates: &mut Vec<Candidate>, path: &str, source: &str) {
    let path = path.trim().to_string();
    let canonical = fs
        .canonicalize(Path::new(&path))
        .map(|value| value.to_string_lossy().into_owned())
        .unwrap_or_else(|_| normalize_key(&path));
    let key = normalize_key(&canonical);

    if let Some(existing) = candidates.iter_mut().find(|item| item.key == key) {
        if !existing.sources.iter().any(|item| item == source) {
            existing.sources.push(source.to_string());
        }
        return;
    }

    candidates.push(Candidate {
        key,
        path,
        sources: vec![source.to_string()],
    });
}

fn list_subdirectories(fs: &dyn FileSystem, directory: &Path) -> io::Result<Vec<String>> {
    match fs.entry_kind(directory)? {
        Some(EntryKind::Directory) => {
            let mut names = Vec::new();
            for name in fs.read_dir_names(directory)? {
                if is_directory(fs, &directory.join(&name)) {
                    names.push(name);
                }
            }
            names.sort();
            Ok(names)
        }
        _ => Ok(Vec::new()),
    }
}

fn directory_exists(fs: &dyn FileSystem, path: &Path) -> io::Result<bool> {
    match fs.entry_kind(path)? {
        Some(EntryKind::Directory) => Ok(true),
        _ => Ok(false),
    }
}

fn inspect_location(
    fs: &dyn FileSystem,
    candidate: &Candidate,
    platform: &Platform,
) -> (AndroidSdkLocation, Vec<DetectionIssue>) {
    let path = Path::new(&candidate.path);
    let mut issues = Vec::new();
    let base = AndroidSdkLocation {
        path: candidate.path.clone(),
        sources: candidate.sources.clone(),
        status: SdkPathStatus::Valid,
        platform_tools: false,
        adb: false,
        cmdline_tools: false,
        platforms: Vec::new(),
        build_tools: Vec::new(),
        issue: None,
    };

    match fs.entry_kind(path) {
        Err(error) if error.kind() == io::ErrorKind::PermissionDenied => {
            let message = format!(
                "Android SDK path {} (from {}) is not accessible.",
                candidate.path,
                candidate.sources.join(", ")
            );
            issues.push(DetectionIssue::warning(message.clone()));
            (
                AndroidSdkLocation {
                    status: SdkPathStatus::Inaccessible,
                    issue: Some(message),
                    ..base
                },
                issues,
            )
        }
        Err(error) => {
            let message = format!(
                "Android SDK path {} (from {}) could not be inspected: {error}",
                candidate.path,
                candidate.sources.join(", ")
            );
            issues.push(DetectionIssue::warning(message.clone()));
            (
                AndroidSdkLocation {
                    status: SdkPathStatus::Inaccessible,
                    issue: Some(message),
                    ..base
                },
                issues,
            )
        }
        Ok(None) => {
            let message = format!(
                "Android SDK path {} (from {}) does not exist.",
                candidate.path,
                candidate.sources.join(", ")
            );
            issues.push(DetectionIssue::warning(message.clone()));
            (
                AndroidSdkLocation {
                    status: SdkPathStatus::Missing,
                    issue: Some(message),
                    ..base
                },
                issues,
            )
        }
        Ok(Some(EntryKind::File | EntryKind::Other)) => {
            let message = format!(
                "Android SDK path {} (from {}) is not a directory.",
                candidate.path,
                candidate.sources.join(", ")
            );
            issues.push(DetectionIssue::warning(message.clone()));
            (
                AndroidSdkLocation {
                    status: SdkPathStatus::NotADirectory,
                    issue: Some(message),
                    ..base
                },
                issues,
            )
        }
        Ok(Some(EntryKind::Directory)) => {
            let platform_tools = match directory_exists(fs, &path.join("platform-tools")) {
                Ok(value) => value,
                Err(error) => {
                    let message = format!(
                        "Android SDK path {} is not fully accessible: {error}",
                        candidate.path
                    );
                    issues.push(DetectionIssue::warning(message.clone()));
                    return (
                        AndroidSdkLocation {
                            status: SdkPathStatus::Inaccessible,
                            issue: Some(message),
                            ..base
                        },
                        issues,
                    );
                }
            };
            let cmdline_tools = match directory_exists(fs, &path.join("cmdline-tools")) {
                Ok(value) => value,
                Err(error) => {
                    let message = format!(
                        "Android SDK path {} is not fully accessible: {error}",
                        candidate.path
                    );
                    issues.push(DetectionIssue::warning(message.clone()));
                    return (
                        AndroidSdkLocation {
                            status: SdkPathStatus::Inaccessible,
                            issue: Some(message),
                            ..base
                        },
                        issues,
                    );
                }
            };
            let platforms = match list_subdirectories(fs, &path.join("platforms")) {
                Ok(value) => value,
                Err(error) => {
                    let message = format!(
                        "Android SDK path {} is not fully accessible: {error}",
                        candidate.path
                    );
                    issues.push(DetectionIssue::warning(message.clone()));
                    return (
                        AndroidSdkLocation {
                            status: SdkPathStatus::Inaccessible,
                            issue: Some(message),
                            ..base
                        },
                        issues,
                    );
                }
            };
            let build_tools = match list_subdirectories(fs, &path.join("build-tools")) {
                Ok(value) => value,
                Err(error) => {
                    let message = format!(
                        "Android SDK path {} is not fully accessible: {error}",
                        candidate.path
                    );
                    issues.push(DetectionIssue::warning(message.clone()));
                    return (
                        AndroidSdkLocation {
                            status: SdkPathStatus::Inaccessible,
                            issue: Some(message),
                            ..base
                        },
                        issues,
                    );
                }
            };
            let adb = is_file(
                fs,
                &path
                    .join("platform-tools")
                    .join(platform.executable_name("adb")),
            );

            let mut issue = None;
            if !platform_tools {
                let message = format!(
                    "Android SDK at {} does not contain a platform-tools directory.",
                    candidate.path
                );
                issue = Some(message.clone());
                issues.push(DetectionIssue::warning(message));
            }

            (
                AndroidSdkLocation {
                    status: SdkPathStatus::Valid,
                    platform_tools,
                    adb,
                    cmdline_tools,
                    platforms,
                    build_tools,
                    issue,
                    ..base
                },
                issues,
            )
        }
    }
}

fn common_sdk_locations(env: &dyn Environment, platform: &Platform) -> Vec<String> {
    let home = env.var("HOME").or_else(|| env.var("USERPROFILE"));
    let mut candidates = Vec::new();

    match platform.family {
        OperatingSystemFamily::Linux => {
            if let Some(home) = home {
                candidates.push(Path::new(&home).join("Android/Sdk"));
            }
        }
        OperatingSystemFamily::Macos => {
            if let Some(home) = home {
                candidates.push(Path::new(&home).join("Library/Android/sdk"));
            }
        }
        OperatingSystemFamily::Windows => {
            if let Some(local) = env.var("LOCALAPPDATA") {
                candidates.push(Path::new(&local).join("Android").join("Sdk"));
            } else if let Some(home) = home {
                candidates.push(
                    Path::new(&home)
                        .join("AppData")
                        .join("Local")
                        .join("Android")
                        .join("Sdk"),
                );
            }
        }
        OperatingSystemFamily::Unknown => {}
    }

    candidates
        .into_iter()
        .map(|path| path.to_string_lossy().into_owned())
        .collect()
}

/// Detect Android SDK locations from environment variables and common paths.
pub fn detect(
    fs: &dyn FileSystem,
    env: &dyn Environment,
    platform: &Platform,
) -> AndroidSdkDetection {
    let android_home = env.var("ANDROID_HOME");
    let android_sdk_root = env.var("ANDROID_SDK_ROOT");
    let mut issues = Vec::new();
    let mut candidates = Vec::new();

    if let Some(value) = &android_home {
        push_candidate(fs, &mut candidates, value, "ANDROID_HOME");
    }
    if let Some(value) = &android_sdk_root {
        push_candidate(fs, &mut candidates, value, "ANDROID_SDK_ROOT");
    }

    for path in common_sdk_locations(env, platform) {
        match fs.entry_kind(Path::new(&path)) {
            Ok(Some(_)) | Err(_) => push_candidate(fs, &mut candidates, &path, "Common location"),
            Ok(None) => {}
        }
    }

    match (&android_home, &android_sdk_root) {
        (Some(home), Some(root)) if normalize_key(home) != normalize_key(root) => {
            issues.push(DetectionIssue::warning(
                "ANDROID_HOME and ANDROID_SDK_ROOT point to different locations. ANDROID_HOME is the primary variable; both locations were inspected.",
            ));
        }
        (None, Some(_)) => issues.push(DetectionIssue::info(
            "ANDROID_SDK_ROOT is recognized for compatibility, but it is deprecated. Use ANDROID_HOME for new configuration.",
        )),
        _ => {}
    }

    let mut locations = Vec::with_capacity(candidates.len());
    for candidate in &candidates {
        let (location, location_issues) = inspect_location(fs, candidate, platform);
        issues.extend(location_issues);
        locations.push(location);
    }

    AndroidSdkDetection {
        android_home,
        android_sdk_root,
        locations,
        issues,
    }
}

#[cfg(test)]
mod tests {
    use super::{detect, SdkPathStatus};
    use crate::detection::environment::MockEnvironment;
    use crate::detection::fs::MockFileSystem;
    use crate::detection::operating_system::{OperatingSystemFamily, Platform};

    const SDK: &str = "/home/alice/Android/Sdk";

    fn linux() -> Platform {
        Platform {
            family: OperatingSystemFamily::Linux,
            architecture: "x86_64".to_string(),
        }
    }

    #[test]
    fn detects_valid_android_sdk_contents() {
        let fs = MockFileSystem::new()
            .with_file(format!("{SDK}/platform-tools/adb"), "")
            .with_dir(format!("{SDK}/cmdline-tools/latest/bin"))
            .with_dir(format!("{SDK}/platforms/android-35"))
            .with_dir(format!("{SDK}/platforms/android-34"))
            .with_dir(format!("{SDK}/build-tools/35.0.0"));
        let env = MockEnvironment::new().with_var("ANDROID_HOME", SDK);

        let detection = detect(&fs, &env, &linux());

        assert_eq!(detection.android_home.as_deref(), Some(SDK));
        assert_eq!(detection.android_sdk_root, None);
        assert_eq!(detection.locations.len(), 1);
        let location = &detection.locations[0];
        assert_eq!(location.status, SdkPathStatus::Valid);
        assert_eq!(location.sources, vec!["ANDROID_HOME".to_string()]);
        assert!(location.platform_tools);
        assert!(location.adb);
        assert!(location.cmdline_tools);
        assert_eq!(location.platforms, vec!["android-34", "android-35"]);
        assert_eq!(location.build_tools, vec!["35.0.0"]);
        assert!(detection.issues.is_empty());
    }

    #[test]
    fn warns_when_platform_tools_is_missing_from_sdk() {
        let fs = MockFileSystem::new().with_dir(SDK);
        let env = MockEnvironment::new().with_var("ANDROID_HOME", SDK);

        let detection = detect(&fs, &env, &linux());

        let location = &detection.locations[0];
        assert_eq!(location.status, SdkPathStatus::Valid);
        assert!(!location.platform_tools);
        assert!(location
            .issue
            .as_deref()
            .unwrap_or("")
            .contains("platform-tools"));
        assert_eq!(detection.issues.len(), 1);
    }

    #[test]
    fn reports_missing_android_home_path() {
        let fs = MockFileSystem::new();
        let env = MockEnvironment::new().with_var("ANDROID_HOME", "/missing/sdk");

        let detection = detect(&fs, &env, &linux());

        assert_eq!(detection.locations.len(), 1);
        let location = &detection.locations[0];
        assert_eq!(location.status, SdkPathStatus::Missing);
        assert!(location
            .issue
            .as_deref()
            .unwrap_or("")
            .contains("does not exist"));
        assert_eq!(detection.issues.len(), 1);
    }

    #[test]
    fn reports_inaccessible_android_sdk_path() {
        let fs = MockFileSystem::new()
            .with_dir(SDK)
            .with_error(SDK, std::io::ErrorKind::PermissionDenied);
        let env = MockEnvironment::new().with_var("ANDROID_HOME", SDK);

        let detection = detect(&fs, &env, &linux());

        let location = &detection.locations[0];
        assert_eq!(location.status, SdkPathStatus::Inaccessible);
        assert!(location
            .issue
            .as_deref()
            .unwrap_or("")
            .contains("not accessible"));
        assert_eq!(detection.issues.len(), 1);
    }

    #[test]
    fn reports_sdk_path_that_is_a_file() {
        let fs = MockFileSystem::new().with_file("/tmp/sdk", "not a directory");
        let env = MockEnvironment::new().with_var("ANDROID_HOME", "/tmp/sdk");

        let detection = detect(&fs, &env, &linux());

        let location = &detection.locations[0];
        assert_eq!(location.status, SdkPathStatus::NotADirectory);
        assert!(location
            .issue
            .as_deref()
            .unwrap_or("")
            .contains("not a directory"));
    }

    #[test]
    fn recognizes_android_sdk_root_for_compatibility_and_warns_for_conflict() {
        let fs = MockFileSystem::new()
            .with_dir("/opt/android-home")
            .with_dir("/opt/android-root");
        let env = MockEnvironment::new()
            .with_var("ANDROID_HOME", "/opt/android-home")
            .with_var("ANDROID_SDK_ROOT", "/opt/android-root");

        let detection = detect(&fs, &env, &linux());

        assert_eq!(detection.locations.len(), 2);
        assert_eq!(
            detection.locations[0].sources,
            vec!["ANDROID_HOME".to_string()]
        );
        assert_eq!(
            detection.locations[1].sources,
            vec!["ANDROID_SDK_ROOT".to_string()]
        );
        assert!(detection
            .issues
            .iter()
            .any(|issue| issue.message.contains("point to different locations")));
    }

    #[test]
    fn reports_deprecated_android_sdk_root_when_used_alone() {
        let fs = MockFileSystem::new().with_dir("/opt/android");
        let env = MockEnvironment::new().with_var("ANDROID_SDK_ROOT", "/opt/android");

        let detection = detect(&fs, &env, &linux());

        assert_eq!(detection.android_home, None);
        assert_eq!(detection.locations.len(), 1);
        assert!(detection
            .issues
            .iter()
            .any(|issue| issue.message.contains("deprecated")));
    }

    #[test]
    fn deduplicates_matching_environment_variables() {
        let fs = MockFileSystem::new()
            .with_dir("/opt/android")
            .with_dir("/opt/android/platform-tools");
        let env = MockEnvironment::new()
            .with_var("ANDROID_HOME", "/opt/android")
            .with_var("ANDROID_SDK_ROOT", "/opt/android/");

        let detection = detect(&fs, &env, &linux());

        assert_eq!(detection.locations.len(), 1);
        assert_eq!(
            detection.locations[0].sources,
            vec!["ANDROID_HOME".to_string(), "ANDROID_SDK_ROOT".to_string()]
        );
        assert!(detection.issues.is_empty());
    }

    #[test]
    fn finds_common_android_sdk_location() {
        let fs = MockFileSystem::new()
            .with_file(format!("{SDK}/platform-tools/adb"), "")
            .with_dir(format!("{SDK}/platforms/android-35"));
        let env = MockEnvironment::new().with_var("HOME", "/home/alice");

        let detection = detect(&fs, &env, &linux());

        assert_eq!(detection.locations.len(), 1);
        let location = &detection.locations[0];
        assert_eq!(location.path, SDK);
        assert_eq!(location.sources, vec!["Common location".to_string()]);
        assert!(location.adb);
    }

    #[test]
    fn skips_missing_common_location_without_noise() {
        let fs = MockFileSystem::new();
        let env = MockEnvironment::new().with_var("HOME", "/home/alice");

        let detection = detect(&fs, &env, &linux());

        assert!(detection.locations.is_empty());
        assert!(detection.issues.is_empty());
    }

    #[test]
    fn finds_windows_common_android_sdk_location() {
        let fs = MockFileSystem::new().with_file(
            "C:/Users/alice/AppData/Local/Android/Sdk/platform-tools/adb.exe",
            "",
        );
        let env = MockEnvironment::new().with_var("LOCALAPPDATA", "C:/Users/alice/AppData/Local");
        let platform = Platform {
            family: OperatingSystemFamily::Windows,
            architecture: "x86_64".to_string(),
        };

        let detection = detect(&fs, &env, &platform);

        assert_eq!(detection.locations.len(), 1);
        let location = &detection.locations[0];
        assert!(location.adb);
        assert_eq!(location.path, "C:/Users/alice/AppData/Local/Android/Sdk");
    }
}
