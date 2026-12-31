use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::detection::environment::Environment;
use crate::detection::executable::{find_in_path, is_file};
use crate::detection::fs::{EntryKind, FileSystem};
use crate::detection::issue::DetectionIssue;
use crate::detection::operating_system::{OperatingSystemFamily, Platform};
use crate::detection::process::CommandRunner;

/// Parsed result of a `java -version` command.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParsedJavaVersion {
    pub version: String,
    pub major_version: u32,
    pub vendor: Option<String>,
}

/// Status of the JAVA_HOME environment variable.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JavaHomeInfo {
    pub value: String,
    pub executable: Option<String>,
    pub exists: bool,
    pub valid: bool,
    pub issue: Option<String>,
}

/// One detected Java installation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JavaInstallation {
    pub executable: String,
    pub home: Option<String>,
    pub version: Option<String>,
    pub major_version: Option<u32>,
    pub vendor: Option<String>,
    pub sources: Vec<String>,
}

/// All detected Java information. Detection never changes an installation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JavaDetection {
    pub java_home: Option<JavaHomeInfo>,
    pub path_java: Option<String>,
    pub installations: Vec<JavaInstallation>,
    pub issues: Vec<DetectionIssue>,
}

fn parse_major(version: &str) -> Option<u32> {
    let mut parts = version.split(['.', '_', '-', '+']);
    let first = parts.next()?.trim().parse::<u32>().ok()?;
    if first == 1 {
        parts.next()?.trim().parse::<u32>().ok()
    } else {
        Some(first)
    }
}

fn parse_vendor(output: &str) -> Option<String> {
    output.lines().find_map(|line| {
        let marker = "Runtime Environment";
        let index = line.find(marker)?;
        let prefix = line[..index].trim();
        if prefix.is_empty() {
            None
        } else {
            Some(prefix.to_string())
        }
    })
}

/// Parse the version, major version and vendor from `java -version` output.
pub fn parse_java_version(output: &str) -> Option<ParsedJavaVersion> {
    let marker = "version \"";
    let start = output.find(marker)? + marker.len();
    let rest = &output[start..];
    let end = rest.find('"')?;
    let version = rest[..end].trim();
    if version.is_empty() {
        return None;
    }
    let major_version = parse_major(version)?;

    Some(ParsedJavaVersion {
        version: version.to_string(),
        major_version,
        vendor: parse_vendor(output),
    })
}

fn installation_home(executable: &Path) -> Option<String> {
    executable
        .parent()
        .and_then(Path::parent)
        .map(|home| home.to_string_lossy().into_owned())
        .filter(|home| !home.is_empty())
}

fn canonical_key(fs: &dyn FileSystem, path: &Path) -> String {
    fs.canonicalize(path)
        .unwrap_or_else(|_| path.to_path_buf())
        .to_string_lossy()
        .into_owned()
}

fn push_candidate(
    fs: &dyn FileSystem,
    candidates: &mut Vec<(String, PathBuf, Vec<String>)>,
    executable: PathBuf,
    source: &str,
) {
    let key = canonical_key(fs, &executable);
    if let Some(existing) = candidates
        .iter_mut()
        .find(|(existing, _, _)| *existing == key)
    {
        if !existing.2.iter().any(|item| item == source) {
            existing.2.push(source.to_string());
        }
        return;
    }
    candidates.push((key, executable, vec![source.to_string()]));
}

fn list_children(fs: &dyn FileSystem, directory: &Path) -> Vec<String> {
    fs.read_dir_names(directory).unwrap_or_default()
}

fn home_base(env: &dyn Environment, family: OperatingSystemFamily) -> Option<String> {
    match family {
        OperatingSystemFamily::Windows => env.var("USERPROFILE").or_else(|| env.var("HOME")),
        _ => env.var("HOME"),
    }
}

fn scan_direct_children(
    fs: &dyn FileSystem,
    root: &Path,
    executable_name: &str,
    suffix: &[&str],
    results: &mut Vec<PathBuf>,
) {
    for child in list_children(fs, root) {
        let mut candidate = root.join(child);
        for part in suffix {
            candidate = candidate.join(part);
        }
        candidate = candidate.join(executable_name);
        if is_file(fs, &candidate) {
            results.push(candidate);
        }
    }
}

fn scan_common_locations(
    fs: &dyn FileSystem,
    env: &dyn Environment,
    platform: &Platform,
) -> Vec<PathBuf> {
    let executable_name = platform.executable_name("java");
    let mut results = Vec::new();

    match platform.family {
        OperatingSystemFamily::Linux => {
            for root in ["/usr/lib/jvm", "/usr/lib64/jvm"] {
                scan_direct_children(
                    fs,
                    Path::new(root),
                    &executable_name,
                    &["bin"],
                    &mut results,
                );
            }
            if let Some(home) = home_base(env, platform.family) {
                for relative in [".jdks", ".sdkman/candidates/java"] {
                    scan_direct_children(
                        fs,
                        &Path::new(&home).join(relative),
                        &executable_name,
                        &["bin"],
                        &mut results,
                    );
                }
            }
        }
        OperatingSystemFamily::Macos => {
            let mut roots = vec![PathBuf::from("/Library/Java/JavaVirtualMachines")];
            if let Some(home) = home_base(env, platform.family) {
                roots.push(Path::new(&home).join("Library/Java/JavaVirtualMachines"));
            }
            for root in roots {
                scan_direct_children(
                    fs,
                    &root,
                    &executable_name,
                    &["Contents", "Home", "bin"],
                    &mut results,
                );
            }
        }
        OperatingSystemFamily::Windows => {
            if let Some(program_files) = env.var("ProgramFiles") {
                let base = Path::new(&program_files);
                for relative in ["Java", "Eclipse Adoptium", "Microsoft", "Zulu", "BellSoft"] {
                    scan_direct_children(
                        fs,
                        &base.join(relative),
                        &executable_name,
                        &["bin"],
                        &mut results,
                    );
                }
            }
            if let Some(home) = home_base(env, platform.family) {
                scan_direct_children(
                    fs,
                    &Path::new(&home).join(".jdks"),
                    &executable_name,
                    &["bin"],
                    &mut results,
                );
            }
        }
        OperatingSystemFamily::Unknown => {}
    }

    results
}

fn inspect_java_home(
    fs: &dyn FileSystem,
    env: &dyn Environment,
    executable_name: &str,
) -> Option<(JavaHomeInfo, Option<PathBuf>)> {
    let value = env.var("JAVA_HOME")?;
    let home = Path::new(&value);
    let executable = home.join("bin").join(executable_name);

    let directory_state = fs.entry_kind(home);
    let exists = matches!(directory_state, Ok(Some(EntryKind::Directory)));
    let executable_state = fs.entry_kind(&executable);

    let (valid, issue, executable_path) = match (directory_state, executable_state) {
        (Err(error), _) if error.kind() == std::io::ErrorKind::PermissionDenied => (
            false,
            Some(format!("JAVA_HOME path {value} is not accessible.")),
            None,
        ),
        (Err(error), _) => (
            false,
            Some(format!(
                "JAVA_HOME path {value} could not be inspected: {error}"
            )),
            None,
        ),
        (Ok(None), _) => (
            false,
            Some(format!(
                "JAVA_HOME points to {value}, but that directory does not exist."
            )),
            None,
        ),
        (Ok(Some(EntryKind::Directory)), Ok(Some(EntryKind::File))) => {
            (true, None, Some(executable.clone()))
        }
        (Ok(Some(EntryKind::Directory)), Err(error))
            if error.kind() == std::io::ErrorKind::PermissionDenied =>
        {
            (
                false,
                Some(format!(
                    "The Java executable under JAVA_HOME {value} is not accessible."
                )),
                None,
            )
        }
        (Ok(Some(EntryKind::Directory)), _) => (
            false,
            Some(format!(
                "JAVA_HOME points to {value}, but no Java executable was found at {}.",
                executable.display()
            )),
            None,
        ),
        (Ok(Some(_)), _) => (
            false,
            Some(format!(
                "JAVA_HOME points to {value}, but it is not a directory."
            )),
            None,
        ),
    };

    Some((
        JavaHomeInfo {
            value,
            executable: executable_path
                .as_ref()
                .map(|path| path.to_string_lossy().into_owned()),
            exists,
            valid,
            issue,
        },
        executable_path,
    ))
}

/// Detect Java installations from JAVA_HOME, PATH and common locations.
pub fn detect(
    fs: &dyn FileSystem,
    env: &dyn Environment,
    process: &dyn CommandRunner,
    platform: &Platform,
) -> JavaDetection {
    let executable_name = platform.executable_name("java");
    let mut issues = Vec::new();
    let mut candidates: Vec<(String, PathBuf, Vec<String>)> = Vec::new();

    let java_home = inspect_java_home(fs, env, &executable_name);
    if let Some((info, executable)) = &java_home {
        if let Some(issue) = &info.issue {
            issues.push(DetectionIssue::warning(issue.clone()));
        }
        if let Some(executable) = executable {
            push_candidate(fs, &mut candidates, executable.clone(), "JAVA_HOME");
        }
    }

    let path_entries = env.path_entries();
    let path_java = find_in_path(fs, &path_entries, &executable_name);
    if let Some(executable) = &path_java {
        push_candidate(fs, &mut candidates, executable.clone(), "PATH");
    }

    for executable in scan_common_locations(fs, env, platform) {
        push_candidate(fs, &mut candidates, executable, "Common location");
    }

    let mut installations = Vec::with_capacity(candidates.len());
    for (_, executable, sources) in candidates {
        let output = process.run(&executable, &["-version"]);
        let mut version = None;
        let mut major_version = None;
        let mut vendor = None;

        match output {
            Ok(output) => {
                let combined = format!("{}\n{}", output.stdout, output.stderr);
                match parse_java_version(&combined) {
                    Some(parsed) => {
                        version = Some(parsed.version);
                        major_version = Some(parsed.major_version);
                        vendor = parsed.vendor;
                    }
                    None => {
                        let suffix = output
                            .exit_code
                            .map(|code| format!(" (exit code {code})"))
                            .unwrap_or_default();
                        issues.push(DetectionIssue::warning(format!(
                            "Could not determine the Java version from {}{suffix}.",
                            executable.display()
                        )));
                    }
                }
            }
            Err(error) => issues.push(DetectionIssue::warning(format!(
                "Could not run {} -version: {error}.",
                executable.display()
            ))),
        }

        installations.push(JavaInstallation {
            home: installation_home(&executable),
            executable: executable.to_string_lossy().into_owned(),
            version,
            major_version,
            vendor,
            sources,
        });
    }

    JavaDetection {
        java_home: java_home.map(|(info, _)| info),
        path_java: path_java.map(|path| path.to_string_lossy().into_owned()),
        installations,
        issues,
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::{detect, parse_java_version, JavaDetection};
    use crate::detection::environment::MockEnvironment;
    use crate::detection::fs::MockFileSystem;
    use crate::detection::operating_system::{OperatingSystemFamily, Platform};
    use crate::detection::process::MockProcess;

    const TEMURIN_17: &str = "openjdk version \"17.0.12\" 2024-07-16\nOpenJDK Runtime Environment Temurin-17.0.12+7 (build 17.0.12+7)\nOpenJDK 64-Bit Server VM Temurin-17.0.12+7 (build 17.0.12+7, mixed mode, sharing)\n";
    const ORACLE_8: &str = "java version \"1.8.0_392\"\nJava(TM) SE Runtime Environment (build 1.8.0_392-b08)\nJava HotSpot(TM) 64-Bit Server VM (build 25.392-b08, mixed mode)\n";
    const JAVA_21: &str =
        "openjdk version \"21.0.4\" 2024-07-16\nOpenJDK Runtime Environment (build 21.0.4+7)\n";

    fn linux() -> Platform {
        Platform {
            family: OperatingSystemFamily::Linux,
            architecture: "x86_64".to_string(),
        }
    }

    #[test]
    fn parses_java_17_version_output() {
        let parsed = parse_java_version(TEMURIN_17).expect("version should parse");
        assert_eq!(parsed.version, "17.0.12");
        assert_eq!(parsed.major_version, 17);
        assert_eq!(parsed.vendor.as_deref(), Some("OpenJDK"));
    }

    #[test]
    fn parses_legacy_java_8_version_output() {
        let parsed = parse_java_version(ORACLE_8).expect("version should parse");
        assert_eq!(parsed.version, "1.8.0_392");
        assert_eq!(parsed.major_version, 8);
    }

    #[test]
    fn parses_java_21_version_output() {
        let parsed = parse_java_version(JAVA_21).expect("version should parse");
        assert_eq!(parsed.version, "21.0.4");
        assert_eq!(parsed.major_version, 21);
    }

    #[test]
    fn rejects_unexpected_java_output() {
        assert_eq!(parse_java_version(""), None);
        assert_eq!(parse_java_version("java version \"\""), None);
        assert_eq!(parse_java_version("unknown tool output"), None);
    }

    #[test]
    fn detects_java_home_path_and_multiple_installations() {
        let fs = MockFileSystem::new()
            .with_file("/opt/jdk-17/bin/java", "")
            .with_file("/usr/lib/jvm/temurin-21/bin/java", "")
            .with_file("/home/alice/.jdks/corretto-8/bin/java", "");
        let env = MockEnvironment::new()
            .with_var("JAVA_HOME", "/opt/jdk-17")
            .with_var("HOME", "/home/alice")
            .with_path(vec![PathBuf::from("/usr/bin")]);
        let process = MockProcess::new()
            .with_response("/opt/jdk-17/bin/java", TEMURIN_17, "", Some(0))
            .with_response("/usr/lib/jvm/temurin-21/bin/java", JAVA_21, "", Some(0))
            .with_response(
                "/home/alice/.jdks/corretto-8/bin/java",
                ORACLE_8,
                "",
                Some(0),
            );

        let detection = detect(&fs, &env, &process, &linux());

        let java_home = detection.java_home.expect("JAVA_HOME should be reported");
        assert_eq!(java_home.value, "/opt/jdk-17");
        assert!(java_home.valid);
        assert!(java_home.exists);
        assert_eq!(
            java_home.executable.as_deref(),
            Some("/opt/jdk-17/bin/java")
        );
        assert_eq!(detection.installations.len(), 3);
        assert_eq!(
            detection.installations[0].sources,
            vec!["JAVA_HOME".to_string()]
        );
        assert_eq!(detection.installations[0].major_version, Some(17));
        assert_eq!(
            detection.installations[0].home.as_deref(),
            Some("/opt/jdk-17")
        );
        assert!(detection
            .installations
            .iter()
            .any(|item| item.executable == "/usr/lib/jvm/temurin-21/bin/java"
                && item.major_version == Some(21)
                && item.sources == vec!["Common location".to_string()]));
        assert!(detection
            .installations
            .iter()
            .any(|item| item.major_version == Some(8)));
        assert!(detection.issues.is_empty());
    }

    #[test]
    fn resolves_java_from_path() {
        let fs = MockFileSystem::new().with_file("/usr/bin/java", "");
        let env = MockEnvironment::new().with_path(vec![PathBuf::from("/usr/bin")]);
        let process = MockProcess::new().with_response("/usr/bin/java", TEMURIN_17, "", Some(0));

        let detection = detect(&fs, &env, &process, &linux());

        assert_eq!(detection.path_java.as_deref(), Some("/usr/bin/java"));
        assert_eq!(detection.installations.len(), 1);
        assert_eq!(detection.installations[0].sources, vec!["PATH".to_string()]);
        assert_eq!(detection.installations[0].major_version, Some(17));
    }

    #[test]
    fn deduplicates_java_home_and_path_to_same_executable() {
        let fs = MockFileSystem::new().with_file("/opt/jdk/bin/java", "");
        let env = MockEnvironment::new()
            .with_var("JAVA_HOME", "/opt/jdk")
            .with_path(vec![PathBuf::from("/opt/jdk/bin")]);
        let process =
            MockProcess::new().with_response("/opt/jdk/bin/java", TEMURIN_17, "", Some(0));

        let detection = detect(&fs, &env, &process, &linux());

        assert_eq!(detection.installations.len(), 1);
        assert_eq!(
            detection.installations[0].sources,
            vec!["JAVA_HOME".to_string(), "PATH".to_string()]
        );
    }

    #[test]
    fn reports_missing_java_home_without_failing() {
        let fs = MockFileSystem::new();
        let env = MockEnvironment::new().with_var("JAVA_HOME", "/missing/jdk");
        let process = MockProcess::new();

        let detection = detect(&fs, &env, &process, &linux());

        let java_home = detection.java_home.expect("JAVA_HOME should be reported");
        assert!(!java_home.valid);
        assert!(!java_home.exists);
        assert!(java_home
            .issue
            .as_deref()
            .unwrap_or("")
            .contains("does not exist"));
        assert_eq!(detection.installations.len(), 0);
        assert_eq!(detection.issues.len(), 1);
    }

    #[test]
    fn reports_inaccessible_java_home() {
        let fs = MockFileSystem::new()
            .with_dir("/opt/jdk")
            .with_error("/opt/jdk", std::io::ErrorKind::PermissionDenied);
        let env = MockEnvironment::new().with_var("JAVA_HOME", "/opt/jdk");
        let process = MockProcess::new();

        let detection = detect(&fs, &env, &process, &linux());

        let java_home = detection.java_home.expect("JAVA_HOME should be reported");
        assert!(!java_home.valid);
        assert!(java_home
            .issue
            .as_deref()
            .unwrap_or("")
            .contains("not accessible"));
    }

    #[test]
    fn reports_java_home_without_executable() {
        let fs = MockFileSystem::new().with_dir("/opt/jdk");
        let env = MockEnvironment::new().with_var("JAVA_HOME", "/opt/jdk");
        let process = MockProcess::new();

        let detection = detect(&fs, &env, &process, &linux());

        let java_home = detection.java_home.expect("JAVA_HOME should be reported");
        assert!(!java_home.valid);
        assert!(java_home.exists);
        assert!(java_home
            .issue
            .as_deref()
            .unwrap_or("")
            .contains("no Java executable"));
    }

    #[test]
    fn reports_command_failure_for_a_detected_java_binary() {
        let fs = MockFileSystem::new().with_file("/usr/bin/java", "");
        let env = MockEnvironment::new().with_path(vec![PathBuf::from("/usr/bin")]);
        let process =
            MockProcess::new().with_error("/usr/bin/java", std::io::ErrorKind::PermissionDenied);

        let detection = detect(&fs, &env, &process, &linux());

        assert_eq!(detection.installations.len(), 1);
        assert_eq!(detection.installations[0].version, None);
        assert_eq!(detection.issues.len(), 1);
    }

    #[test]
    fn detects_nothing_when_no_java_is_present() {
        let fs = MockFileSystem::new();
        let env = MockEnvironment::new();
        let process = MockProcess::new();

        let detection: JavaDetection = detect(&fs, &env, &process, &linux());

        assert_eq!(detection.java_home, None);
        assert_eq!(detection.path_java, None);
        assert!(detection.installations.is_empty());
        assert!(detection.issues.is_empty());
    }

    #[test]
    fn detects_macos_and_windows_java_locations() {
        let mac_fs = MockFileSystem::new().with_file(
            "/Library/Java/JavaVirtualMachines/temurin-17.jdk/Contents/Home/bin/java",
            "",
        );
        let mac_env = MockEnvironment::new();
        let mac_process = MockProcess::new().with_response(
            "/Library/Java/JavaVirtualMachines/temurin-17.jdk/Contents/Home/bin/java",
            TEMURIN_17,
            "",
            Some(0),
        );
        let mac = Platform {
            family: OperatingSystemFamily::Macos,
            architecture: "aarch64".to_string(),
        };

        let mac_detection = detect(&mac_fs, &mac_env, &mac_process, &mac);
        assert_eq!(mac_detection.installations.len(), 1);
        assert_eq!(mac_detection.installations[0].major_version, Some(17));

        let win_fs = MockFileSystem::new()
            .with_file("C:/Program Files/Eclipse Adoptium/jdk-21/bin/java.exe", "");
        let win_env = MockEnvironment::new().with_var("ProgramFiles", "C:/Program Files");
        let win_process = MockProcess::new().with_response(
            "C:/Program Files/Eclipse Adoptium/jdk-21/bin/java.exe",
            JAVA_21,
            "",
            Some(0),
        );
        let windows = Platform {
            family: OperatingSystemFamily::Windows,
            architecture: "x86_64".to_string(),
        };

        let win_detection = detect(&win_fs, &win_env, &win_process, &windows);
        assert_eq!(win_detection.installations.len(), 1);
        assert_eq!(win_detection.installations[0].major_version, Some(21));
    }
}
