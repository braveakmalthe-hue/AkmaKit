use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::detection::architecture::normalize_architecture;
use crate::detection::environment::Environment;
use crate::detection::fs::FileSystem;
use crate::detection::issue::DetectionIssue;
use crate::detection::process::CommandRunner;

/// Supported operating system families.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum OperatingSystemFamily {
    Linux,
    Windows,
    Macos,
    Unknown,
}

/// The running platform used to select detection behavior.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Platform {
    pub family: OperatingSystemFamily,
    pub architecture: String,
}

impl Platform {
    pub fn current() -> Self {
        let family = if cfg!(target_os = "linux") {
            OperatingSystemFamily::Linux
        } else if cfg!(target_os = "windows") {
            OperatingSystemFamily::Windows
        } else if cfg!(target_os = "macos") {
            OperatingSystemFamily::Macos
        } else {
            OperatingSystemFamily::Unknown
        };

        Self {
            family,
            architecture: normalize_architecture(std::env::consts::ARCH),
        }
    }

    pub fn executable_name(&self, base: &str) -> String {
        if self.family == OperatingSystemFamily::Windows {
            format!("{base}.exe")
        } else {
            base.to_string()
        }
    }
}

/// Parsed fields from a Linux `os-release` file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct LinuxDistribution {
    pub id: Option<String>,
    pub name: Option<String>,
    pub version_id: Option<String>,
    pub version: Option<String>,
    pub pretty_name: Option<String>,
    pub id_like: Vec<String>,
}

impl LinuxDistribution {
    pub fn is_detected(&self) -> bool {
        self.id.is_some()
            || self.name.is_some()
            || self.version_id.is_some()
            || self.version.is_some()
            || self.pretty_name.is_some()
            || !self.id_like.is_empty()
    }
}

/// Operating system, version, architecture and Linux distribution data.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OperatingSystemInfo {
    pub family: OperatingSystemFamily,
    pub name: String,
    pub version: Option<String>,
    pub kernel_version: Option<String>,
    pub architecture: String,
    pub distribution: Option<LinuxDistribution>,
    pub issues: Vec<DetectionIssue>,
}

fn parse_os_release_value(raw: &str) -> String {
    let raw = raw.trim();
    if raw.len() >= 2 {
        let bytes = raw.as_bytes();
        if (bytes[0] == b'"' && bytes[raw.len() - 1] == b'"')
            || (bytes[0] == b'\'' && bytes[raw.len() - 1] == b'\'')
        {
            let inner = &raw[1..raw.len() - 1];
            if bytes[0] == b'"' {
                let mut result = String::new();
                let mut chars = inner.chars();
                while let Some(character) = chars.next() {
                    if character == '\\' {
                        if let Some(next) = chars.next() {
                            result.push(next);
                        } else {
                            result.push(character);
                        }
                    } else {
                        result.push(character);
                    }
                }
                return result;
            }
            return inner.to_string();
        }
    }
    raw.to_string()
}

/// Parse Linux distribution metadata from `os-release` content.
pub fn parse_os_release(content: &str) -> LinuxDistribution {
    let mut distribution = LinuxDistribution::default();

    for line in content.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let value = parse_os_release_value(value);
        if value.is_empty() {
            continue;
        }

        match key.trim() {
            "ID" => distribution.id = Some(value.to_ascii_lowercase()),
            "NAME" => distribution.name = Some(value),
            "VERSION_ID" => distribution.version_id = Some(value),
            "VERSION" => distribution.version = Some(value),
            "PRETTY_NAME" => distribution.pretty_name = Some(value),
            "ID_LIKE" => {
                distribution.id_like = value
                    .split_whitespace()
                    .map(|item| item.to_ascii_lowercase())
                    .collect();
            }
            _ => {}
        }
    }

    distribution
}

fn first_non_empty(values: &[Option<String>]) -> Option<String> {
    values
        .iter()
        .flatten()
        .map(|value| value.trim().to_string())
        .find(|value| !value.is_empty())
}

fn detect_linux_distribution(
    fs: &dyn FileSystem,
    issues: &mut Vec<DetectionIssue>,
) -> Option<LinuxDistribution> {
    let candidates = [
        Path::new("/etc/os-release"),
        Path::new("/usr/lib/os-release"),
    ];
    let mut errors = Vec::new();

    for path in candidates {
        match fs.read_to_string(path) {
            Ok(content) => {
                let distribution = parse_os_release(&content);
                if distribution.is_detected() {
                    return Some(distribution);
                }
                errors.push(format!("{} has no recognized fields", path.display()));
                break;
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
            Err(error) => {
                errors.push(format!("{}: {error}", path.display()));
                break;
            }
        }
    }

    issues.push(DetectionIssue::warning(format!(
        "Linux distribution information is unknown. {}",
        if errors.is_empty() {
            "No os-release file was found.".to_string()
        } else {
            errors.join("; ")
        }
    )));
    None
}

fn detect_kernel_version(fs: &dyn FileSystem) -> Option<String> {
    fs.read_to_string(Path::new("/proc/sys/kernel/osrelease"))
        .ok()
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
}

fn detect_windows_version(process: &dyn CommandRunner) -> Option<String> {
    let output = process.run(Path::new("cmd"), &["/C", "ver"]).ok()?;
    let line = output
        .stdout
        .lines()
        .map(str::trim)
        .find(|line| !line.is_empty())?;
    let value = line
        .split_once('[')
        .and_then(|(_, rest)| rest.split_once(']'))
        .map(|(inside, _)| inside)
        .unwrap_or(line)
        .trim();
    let value = value.strip_prefix("Version ").unwrap_or(value).trim();
    if value.is_empty() {
        None
    } else {
        Some(value.to_string())
    }
}

fn detect_macos_version(process: &dyn CommandRunner) -> Option<String> {
    let output = process
        .run(Path::new("sw_vers"), &["-productVersion"])
        .ok()?;
    let version = output.stdout.trim();
    if output.exit_code == Some(0) && !version.is_empty() {
        Some(version.to_string())
    } else {
        None
    }
}

/// Detect the operating system, version, architecture and Linux distribution.
pub fn detect(
    fs: &dyn FileSystem,
    env: &dyn Environment,
    process: &dyn CommandRunner,
    platform: &Platform,
) -> OperatingSystemInfo {
    let mut issues = Vec::new();
    let architecture = normalize_architecture(&platform.architecture);

    match platform.family {
        OperatingSystemFamily::Linux => {
            let distribution = detect_linux_distribution(fs, &mut issues);
            let kernel_version = detect_kernel_version(fs);
            let version = distribution
                .as_ref()
                .and_then(|distro| {
                    first_non_empty(&[
                        distro.version.clone(),
                        distro.version_id.clone(),
                        distro.pretty_name.clone(),
                    ])
                })
                .or_else(|| kernel_version.clone());

            OperatingSystemInfo {
                family: platform.family,
                name: "Linux".to_string(),
                version,
                kernel_version,
                architecture,
                distribution,
                issues,
            }
        }
        OperatingSystemFamily::Windows => {
            let version = detect_windows_version(process);
            OperatingSystemInfo {
                family: platform.family,
                name: "Windows".to_string(),
                version,
                kernel_version: None,
                architecture,
                distribution: None,
                issues,
            }
        }
        OperatingSystemFamily::Macos => {
            let version = detect_macos_version(process);
            OperatingSystemInfo {
                family: platform.family,
                name: "macOS".to_string(),
                version,
                kernel_version: None,
                architecture,
                distribution: None,
                issues,
            }
        }
        OperatingSystemFamily::Unknown => {
            let os_name = env
                .var("OSTYPE")
                .or_else(|| env.var("OS"))
                .unwrap_or_else(|| "Unknown".to_string());
            issues.push(DetectionIssue::warning(
                "This operating system is not supported by AkmaKit detection.",
            ));
            OperatingSystemInfo {
                family: platform.family,
                name: os_name,
                version: None,
                kernel_version: None,
                architecture,
                distribution: None,
                issues,
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{detect, parse_os_release, LinuxDistribution, OperatingSystemFamily, Platform};
    use crate::detection::environment::MockEnvironment;
    use crate::detection::fs::MockFileSystem;
    use crate::detection::process::MockProcess;

    const UBUNTU_OS_RELEASE: &str = r#"PRETTY_NAME="Ubuntu 24.04.1 LTS"
NAME="Ubuntu"
VERSION_ID="24.04"
VERSION="24.04.1 LTS (Noble Numbat)"
ID=ubuntu
ID_LIKE=debian
HOME_URL="https://www.ubuntu.com/"
SUPPORT_URL="https://help.ubuntu.com/"
BUG_REPORT_URL="https://bugs.launchpad.net/ubuntu/"
PRIVACY_POLICY_URL="https://www.ubuntu.com/legal/terms-and-policies/privacy-policy"
UBUNTU_CODENAME=noble
LOGO=ubuntu-logo
"#;

    #[test]
    fn parses_ubuntu_os_release_fixture() {
        let distribution = parse_os_release(UBUNTU_OS_RELEASE);

        assert_eq!(distribution.id.as_deref(), Some("ubuntu"));
        assert_eq!(distribution.name.as_deref(), Some("Ubuntu"));
        assert_eq!(distribution.version_id.as_deref(), Some("24.04"));
        assert_eq!(
            distribution.version.as_deref(),
            Some("24.04.1 LTS (Noble Numbat)")
        );
        assert_eq!(
            distribution.pretty_name.as_deref(),
            Some("Ubuntu 24.04.1 LTS")
        );
        assert_eq!(distribution.id_like, vec!["debian".to_string()]);
    }

    #[test]
    fn parses_quoted_escaped_and_unquoted_values() {
        let content = "ID=\"arch\"\nNAME='Arch Linux'\nPRETTY_NAME=\"Arch Linux \\\"Rolling\\\"\"\nID_LIKE=\"arch\"\nVERSION_ID=2026.01\n# comment\nINVALID LINE\n";
        let distribution = parse_os_release(content);

        assert_eq!(distribution.id.as_deref(), Some("arch"));
        assert_eq!(distribution.name.as_deref(), Some("Arch Linux"));
        assert_eq!(
            distribution.pretty_name.as_deref(),
            Some("Arch Linux \"Rolling\"")
        );
        assert_eq!(distribution.version_id.as_deref(), Some("2026.01"));
        assert!(distribution.is_detected());
    }

    #[test]
    fn empty_os_release_is_not_detected() {
        assert!(!parse_os_release("# only a comment\n").is_detected());
        assert_eq!(parse_os_release(""), LinuxDistribution::default());
    }

    #[test]
    fn reports_linux_distribution_and_kernel_from_fixtures() {
        let fs = MockFileSystem::new()
            .with_file("/etc/os-release", UBUNTU_OS_RELEASE)
            .with_file("/proc/sys/kernel/osrelease", "6.8.0-45-generic\n");
        let env = MockEnvironment::new();
        let process = MockProcess::new();
        let platform = Platform {
            family: OperatingSystemFamily::Linux,
            architecture: "amd64".to_string(),
        };

        let info = detect(&fs, &env, &process, &platform);

        assert_eq!(info.family, OperatingSystemFamily::Linux);
        assert_eq!(info.name, "Linux");
        assert_eq!(info.architecture, "x86_64");
        assert_eq!(info.version.as_deref(), Some("24.04.1 LTS (Noble Numbat)"));
        assert_eq!(info.kernel_version.as_deref(), Some("6.8.0-45-generic"));
        let distribution = info.distribution.expect("distribution should be parsed");
        assert_eq!(distribution.id.as_deref(), Some("ubuntu"));
        assert!(info.issues.is_empty());
    }

    #[test]
    fn uses_usr_lib_os_release_when_etc_is_missing() {
        let fs = MockFileSystem::new().with_file(
            "/usr/lib/os-release",
            "ID=fedora\nNAME=\"Fedora Linux\"\nVERSION_ID=41\nPRETTY_NAME=\"Fedora Linux 41 (Workstation Edition)\"\n",
        );
        let env = MockEnvironment::new();
        let process = MockProcess::new();
        let platform = Platform {
            family: OperatingSystemFamily::Linux,
            architecture: "x86_64".to_string(),
        };

        let info = detect(&fs, &env, &process, &platform);

        let distribution = info
            .distribution
            .expect("fallback distribution should be parsed");
        assert_eq!(distribution.id.as_deref(), Some("fedora"));
        assert_eq!(distribution.version_id.as_deref(), Some("41"));
        assert!(info.issues.is_empty());
    }

    #[test]
    fn reports_unknown_linux_distribution_without_panicking() {
        let fs = MockFileSystem::new();
        let env = MockEnvironment::new();
        let process = MockProcess::new();
        let platform = Platform {
            family: OperatingSystemFamily::Linux,
            architecture: "x86_64".to_string(),
        };

        let info = detect(&fs, &env, &process, &platform);

        assert!(info.distribution.is_none());
        assert_eq!(info.version, None);
        assert_eq!(info.issues.len(), 1);
        assert!(info.issues[0]
            .message
            .contains("distribution information is unknown"));
    }

    #[test]
    fn reports_macos_version_from_fixture_command() {
        let fs = MockFileSystem::new();
        let env = MockEnvironment::new();
        let process = MockProcess::new().with_response("sw_vers", "15.2\n", "", Some(0));
        let platform = Platform {
            family: OperatingSystemFamily::Macos,
            architecture: "arm64".to_string(),
        };

        let info = detect(&fs, &env, &process, &platform);

        assert_eq!(info.family, OperatingSystemFamily::Macos);
        assert_eq!(info.name, "macOS");
        assert_eq!(info.version.as_deref(), Some("15.2"));
        assert_eq!(info.architecture, "aarch64");
        assert!(info.distribution.is_none());
    }

    #[test]
    fn reports_windows_version_from_fixture_command() {
        let fs = MockFileSystem::new();
        let env = MockEnvironment::new();
        let process = MockProcess::new().with_response(
            "cmd",
            "\r\nMicrosoft Windows [Version 10.0.26100.2894]\r\n",
            "",
            Some(0),
        );
        let platform = Platform {
            family: OperatingSystemFamily::Windows,
            architecture: "x86_64".to_string(),
        };

        let info = detect(&fs, &env, &process, &platform);

        assert_eq!(info.family, OperatingSystemFamily::Windows);
        assert_eq!(info.name, "Windows");
        assert_eq!(info.version.as_deref(), Some("10.0.26100.2894"));
        assert_eq!(info.architecture, "x86_64");
    }

    #[test]
    fn reports_unknown_platform_honestly() {
        let fs = MockFileSystem::new();
        let env = MockEnvironment::new().with_var("OSTYPE", "plan9");
        let process = MockProcess::new();
        let platform = Platform {
            family: OperatingSystemFamily::Unknown,
            architecture: "mips".to_string(),
        };

        let info = detect(&fs, &env, &process, &platform);

        assert_eq!(info.family, OperatingSystemFamily::Unknown);
        assert_eq!(info.name, "plan9");
        assert_eq!(info.version, None);
        assert_eq!(info.issues.len(), 1);
        assert!(info.issues[0].message.contains("not supported"));
    }

    #[test]
    fn handles_permission_denied_os_release() {
        let fs = MockFileSystem::new()
            .with_error("/etc/os-release", std::io::ErrorKind::PermissionDenied);
        let env = MockEnvironment::new();
        let process = MockProcess::new();
        let platform = Platform {
            family: OperatingSystemFamily::Linux,
            architecture: "x86_64".to_string(),
        };

        let info = detect(&fs, &env, &process, &platform);

        assert!(info.distribution.is_none());
        assert_eq!(info.issues.len(), 1);
        assert!(info.issues[0].message.contains("os-release"));
    }
}
