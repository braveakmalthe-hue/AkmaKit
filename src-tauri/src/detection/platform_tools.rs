use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::detection::android_sdk::{AndroidSdkDetection, SdkPathStatus};
use crate::detection::environment::Environment;
use crate::detection::executable::{find_in_path, is_file};
use crate::detection::fs::FileSystem;
use crate::detection::issue::DetectionIssue;
use crate::detection::operating_system::Platform;
use crate::detection::process::CommandRunner;

/// One place where an executable was found.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ToolLocation {
    pub source: String,
    pub path: String,
}

/// Detection result for one Android platform tool.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ToolDetection {
    pub name: String,
    pub found: bool,
    pub executable: Option<String>,
    pub version: Option<String>,
    pub locations: Vec<ToolLocation>,
    pub issues: Vec<DetectionIssue>,
}

/// Detection result for `adb` and `fastboot`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlatformToolsDetection {
    pub adb: ToolDetection,
    pub fastboot: ToolDetection,
}

/// Parse the version from `adb version` output.
pub fn parse_adb_version(output: &str) -> Option<String> {
    for line in output.lines() {
        let line = line.trim();
        if let Some(rest) = line.strip_prefix("Version ") {
            let version = rest.trim();
            if !version.is_empty() {
                return Some(version.to_string());
            }
        }
    }
    for line in output.lines() {
        if let Some(index) = line.find("Android Debug Bridge version ") {
            let rest = line[index + "Android Debug Bridge version ".len()..].trim();
            if let Some(version) = rest.split_whitespace().next() {
                return Some(version.to_string());
            }
        }
    }
    None
}

/// Parse the version from `fastboot --version` output.
pub fn parse_fastboot_version(output: &str) -> Option<String> {
    for line in output.lines() {
        let line = line.trim();
        let rest = line
            .strip_prefix("fastboot version ")
            .or_else(|| line.strip_prefix("Version "))
            .or_else(|| line.strip_prefix("version "));
        if let Some(rest) = rest {
            if let Some(version) = rest.split_whitespace().next() {
                if !version.is_empty() {
                    return Some(version.to_string());
                }
            }
        }
    }
    None
}

fn canonical_key(fs: &dyn FileSystem, path: &Path) -> String {
    fs.canonicalize(path)
        .unwrap_or_else(|_| path.to_path_buf())
        .to_string_lossy()
        .into_owned()
}

fn collect_locations(
    fs: &dyn FileSystem,
    env: &dyn Environment,
    sdk: &AndroidSdkDetection,
    tool: &str,
    platform: &Platform,
) -> Vec<ToolLocation> {
    let executable_name = platform.executable_name(tool);
    let mut seen = std::collections::BTreeSet::new();
    let mut locations = Vec::new();

    let mut push = |source: &str, path: PathBuf| {
        let key = canonical_key(fs, &path);
        if seen.insert(key) {
            locations.push(ToolLocation {
                source: source.to_string(),
                path: path.to_string_lossy().into_owned(),
            });
        }
    };

    if let Some(path) = find_in_path(fs, &env.path_entries(), &executable_name) {
        push("PATH", path);
    }

    for sdk_location in &sdk.locations {
        if sdk_location.status != SdkPathStatus::Valid || !sdk_location.platform_tools {
            continue;
        }
        let candidate = Path::new(&sdk_location.path)
            .join("platform-tools")
            .join(&executable_name);
        if is_file(fs, &candidate) {
            push("Android SDK platform-tools", candidate);
        }
    }

    locations
}

struct ToolSpec {
    name: &'static str,
    version_args: &'static [&'static str],
    parse_version: fn(&str) -> Option<String>,
}

const ADB: ToolSpec = ToolSpec {
    name: "adb",
    version_args: &["version"],
    parse_version: parse_adb_version,
};

const FASTBOOT: ToolSpec = ToolSpec {
    name: "fastboot",
    version_args: &["--version"],
    parse_version: parse_fastboot_version,
};

fn detect_tool(
    fs: &dyn FileSystem,
    env: &dyn Environment,
    process: &dyn CommandRunner,
    sdk: &AndroidSdkDetection,
    platform: &Platform,
    spec: &ToolSpec,
) -> ToolDetection {
    let locations = collect_locations(fs, env, sdk, spec.name, platform);
    let executable = locations.first().map(|location| location.path.clone());
    let mut version = None;
    let mut issues = Vec::new();

    if let Some(executable_path) = &executable {
        match process.run(Path::new(executable_path), spec.version_args) {
            Ok(output) => {
                let combined = format!("{}\n{}", output.stdout, output.stderr);
                match (spec.parse_version)(&combined) {
                    Some(parsed) => version = Some(parsed),
                    None => {
                        let suffix = output
                            .exit_code
                            .map(|code| format!(" (exit code {code})"))
                            .unwrap_or_default();
                        issues.push(DetectionIssue::warning(format!(
                            "Could not determine the {} version from {executable_path}{suffix}.",
                            spec.name
                        )));
                    }
                }
            }
            Err(error) => issues.push(DetectionIssue::warning(format!(
                "Could not run {executable_path} {}: {error}.",
                spec.version_args.join(" ")
            ))),
        }
    }

    ToolDetection {
        name: spec.name.to_string(),
        found: executable.is_some(),
        executable,
        version,
        locations,
        issues,
    }
}

/// Detect `adb` and `fastboot` from PATH and detected Android SDK locations.
pub fn detect(
    fs: &dyn FileSystem,
    env: &dyn Environment,
    process: &dyn CommandRunner,
    sdk: &AndroidSdkDetection,
    platform: &Platform,
) -> PlatformToolsDetection {
    PlatformToolsDetection {
        adb: detect_tool(fs, env, process, sdk, platform, &ADB),
        fastboot: detect_tool(fs, env, process, sdk, platform, &FASTBOOT),
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::{detect, parse_adb_version, parse_fastboot_version};
    use crate::detection::android_sdk;
    use crate::detection::environment::MockEnvironment;
    use crate::detection::fs::MockFileSystem;
    use crate::detection::operating_system::{OperatingSystemFamily, Platform};
    use crate::detection::process::MockProcess;

    const ADB_MODERN: &str = "Android Debug Bridge version 1.0.41\nVersion 35.0.2-12147458\nInstalled as /usr/bin/adb\nRunning on Linux 6.8.0\n";
    const ADB_LEGACY: &str = "Android Debug Bridge version 1.0.41\n";
    const FASTBOOT: &str = "fastboot version 35.0.2-12147458\nInstalled as /usr/bin/fastboot\n";

    fn linux() -> Platform {
        Platform {
            family: OperatingSystemFamily::Linux,
            architecture: "x86_64".to_string(),
        }
    }

    #[test]
    fn parses_adb_versions() {
        assert_eq!(
            parse_adb_version(ADB_MODERN).as_deref(),
            Some("35.0.2-12147458")
        );
        assert_eq!(parse_adb_version(ADB_LEGACY).as_deref(), Some("1.0.41"));
        assert_eq!(parse_adb_version("unexpected output"), None);
    }

    #[test]
    fn parses_fastboot_versions() {
        assert_eq!(
            parse_fastboot_version(FASTBOOT).as_deref(),
            Some("35.0.2-12147458")
        );
        assert_eq!(
            parse_fastboot_version("Version 34.0.4-android-tools"),
            Some("34.0.4-android-tools".to_string())
        );
        assert_eq!(parse_fastboot_version("unexpected output"), None);
    }

    #[test]
    fn detects_tools_from_path() {
        let fs = MockFileSystem::new()
            .with_file("/usr/bin/adb", "")
            .with_file("/usr/bin/fastboot", "");
        let env = MockEnvironment::new().with_path(vec![PathBuf::from("/usr/bin")]);
        let sdk = android_sdk::detect(&fs, &env, &linux());
        let process = MockProcess::new()
            .with_response("/usr/bin/adb", ADB_MODERN, "", Some(0))
            .with_response("/usr/bin/fastboot", FASTBOOT, "", Some(0));

        let tools = detect(&fs, &env, &process, &sdk, &linux());

        assert!(tools.adb.found);
        assert_eq!(tools.adb.executable.as_deref(), Some("/usr/bin/adb"));
        assert_eq!(tools.adb.version.as_deref(), Some("35.0.2-12147458"));
        assert_eq!(tools.adb.locations[0].source, "PATH");
        assert!(tools.fastboot.found);
        assert_eq!(tools.fastboot.version.as_deref(), Some("35.0.2-12147458"));
        assert!(tools.adb.issues.is_empty());
        assert!(tools.fastboot.issues.is_empty());
    }

    #[test]
    fn detects_tools_from_existing_android_sdk() {
        let sdk_path = "/home/alice/Android/Sdk";
        let fs = MockFileSystem::new()
            .with_file(format!("{sdk_path}/platform-tools/adb"), "")
            .with_file(format!("{sdk_path}/platform-tools/fastboot"), "");
        let env = MockEnvironment::new().with_var("ANDROID_HOME", sdk_path);
        let sdk = android_sdk::detect(&fs, &env, &linux());
        let process = MockProcess::new()
            .with_response(
                &format!("{sdk_path}/platform-tools/adb"),
                ADB_MODERN,
                "",
                Some(0),
            )
            .with_response(
                &format!("{sdk_path}/platform-tools/fastboot"),
                FASTBOOT,
                "",
                Some(0),
            );

        let tools = detect(&fs, &env, &process, &sdk, &linux());

        assert!(tools.adb.found);
        assert_eq!(tools.adb.locations[0].source, "Android SDK platform-tools");
        assert_eq!(tools.adb.version.as_deref(), Some("35.0.2-12147458"));
    }

    #[test]
    fn reports_tools_from_both_path_and_sdk() {
        let sdk_path = "/home/alice/Android/Sdk";
        let fs = MockFileSystem::new()
            .with_file("/usr/bin/adb", "")
            .with_file(format!("{sdk_path}/platform-tools/adb"), "");
        let env = MockEnvironment::new()
            .with_var("ANDROID_HOME", sdk_path)
            .with_path(vec![PathBuf::from("/usr/bin")]);
        let sdk = android_sdk::detect(&fs, &env, &linux());
        let process = MockProcess::new().with_response("/usr/bin/adb", ADB_MODERN, "", Some(0));

        let tools = detect(&fs, &env, &process, &sdk, &linux());

        assert_eq!(tools.adb.locations.len(), 2);
        assert_eq!(tools.adb.locations[0].source, "PATH");
        assert_eq!(tools.adb.locations[1].source, "Android SDK platform-tools");
        assert_eq!(tools.adb.executable.as_deref(), Some("/usr/bin/adb"));
    }

    #[test]
    fn reports_missing_commands_gracefully() {
        let fs = MockFileSystem::new();
        let env = MockEnvironment::new();
        let sdk = android_sdk::detect(&fs, &env, &linux());
        let process = MockProcess::new();

        let tools = detect(&fs, &env, &process, &sdk, &linux());

        assert!(!tools.adb.found);
        assert_eq!(tools.adb.executable, None);
        assert_eq!(tools.adb.version, None);
        assert!(tools.adb.locations.is_empty());
        assert!(!tools.fastboot.found);
        assert!(tools.adb.issues.is_empty());
    }

    #[test]
    fn reports_version_command_errors() {
        let fs = MockFileSystem::new().with_file("/usr/bin/adb", "");
        let env = MockEnvironment::new().with_path(vec![PathBuf::from("/usr/bin")]);
        let sdk = android_sdk::detect(&fs, &env, &linux());
        let process =
            MockProcess::new().with_error("/usr/bin/adb", std::io::ErrorKind::PermissionDenied);

        let tools = detect(&fs, &env, &process, &sdk, &linux());

        assert!(tools.adb.found);
        assert_eq!(tools.adb.version, None);
        assert_eq!(tools.adb.issues.len(), 1);
    }

    #[test]
    fn reports_unexpected_version_output() {
        let fs = MockFileSystem::new().with_file("/usr/bin/adb", "");
        let env = MockEnvironment::new().with_path(vec![PathBuf::from("/usr/bin")]);
        let sdk = android_sdk::detect(&fs, &env, &linux());
        let process = MockProcess::new().with_response("/usr/bin/adb", "unknown", "", Some(0));

        let tools = detect(&fs, &env, &process, &sdk, &linux());

        assert!(tools.adb.found);
        assert_eq!(tools.adb.version, None);
        assert_eq!(tools.adb.issues.len(), 1);
    }

    #[test]
    fn detects_windows_executables_from_path() {
        let fs = MockFileSystem::new().with_file("C:/Android/platform-tools/adb.exe", "");
        let env =
            MockEnvironment::new().with_path(vec![PathBuf::from("C:/Android/platform-tools")]);
        let platform = Platform {
            family: OperatingSystemFamily::Windows,
            architecture: "x86_64".to_string(),
        };
        let sdk = android_sdk::detect(&fs, &env, &platform);
        let process = MockProcess::new().with_response(
            "C:/Android/platform-tools/adb.exe",
            ADB_MODERN,
            "",
            Some(0),
        );

        let tools = detect(&fs, &env, &process, &sdk, &platform);

        assert!(tools.adb.found);
        assert_eq!(
            tools.adb.executable.as_deref(),
            Some("C:/Android/platform-tools/adb.exe")
        );
        assert!(!tools.fastboot.found);
    }
}
