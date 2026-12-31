//! Read-only system detection for AkmaKit.
//!
//! The modules in this tree inspect the operating system, desktop session, shell,
//! relevant environment variables, Java installations, Android SDK locations and
//! Android platform tools. Detection never installs, downloads or changes anything.

pub mod android_sdk;
pub mod architecture;
pub mod desktop_environment;
pub mod environment;
pub mod executable;
pub mod fs;
pub mod issue;
pub mod java;
pub mod operating_system;
pub mod platform_tools;
pub mod process;
pub mod shell;

use serde::{Deserialize, Serialize};

use crate::detection::environment::{Environment, SystemEnvironment};
use crate::detection::fs::{FileSystem, SystemFileSystem};
use crate::detection::operating_system::Platform;
use crate::detection::process::{CommandRunner, SystemCommandRunner};

/// Complete structured system detection report sent to the frontend.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SystemReport {
    pub operating_system: operating_system::OperatingSystemInfo,
    pub desktop_environment: desktop_environment::DesktopEnvironmentInfo,
    pub shell: shell::ShellInfo,
    pub environment: environment::EnvironmentInfo,
    pub java: java::JavaDetection,
    pub android_sdk: android_sdk::AndroidSdkDetection,
    pub platform_tools: platform_tools::PlatformToolsDetection,
}

/// Dependencies used for one detection run. Tests provide deterministic doubles.
pub struct DetectionContext<'a> {
    pub fs: &'a dyn FileSystem,
    pub env: &'a dyn Environment,
    pub process: &'a dyn CommandRunner,
    pub platform: &'a Platform,
}

/// Run every read-only detection step with the given context.
pub fn detect_system_with(context: &DetectionContext<'_>) -> SystemReport {
    let operating_system =
        operating_system::detect(context.fs, context.env, context.process, context.platform);
    let desktop_environment = desktop_environment::detect(context.env, context.platform.family);
    let shell = shell::detect(context.fs, context.env, context.platform.family);
    let environment = environment::detect(
        context.fs,
        context.env,
        context.platform.family == operating_system::OperatingSystemFamily::Windows,
    );
    let java = java::detect(context.fs, context.env, context.process, context.platform);
    let android_sdk = android_sdk::detect(context.fs, context.env, context.platform);
    let platform_tools = platform_tools::detect(
        context.fs,
        context.env,
        context.process,
        &android_sdk,
        context.platform,
    );

    SystemReport {
        operating_system,
        desktop_environment,
        shell,
        environment,
        java,
        android_sdk,
        platform_tools,
    }
}

/// Detect the current system using real, read-only platform access.
pub fn detect_system() -> SystemReport {
    let fs = SystemFileSystem;
    let env = SystemEnvironment;
    let process = SystemCommandRunner;
    let platform = Platform::current();
    let context = DetectionContext {
        fs: &fs,
        env: &env,
        process: &process,
        platform: &platform,
    };

    detect_system_with(&context)
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::{detect_system_with, DetectionContext, SystemReport};
    use crate::detection::android_sdk::SdkPathStatus;
    use crate::detection::environment::MockEnvironment;
    use crate::detection::fs::MockFileSystem;
    use crate::detection::operating_system::{OperatingSystemFamily, Platform};
    use crate::detection::process::MockProcess;

    const OS_RELEASE: &str = "ID=endeavouros\nNAME=\"EndeavourOS\"\nVERSION_ID=\"2026.01\"\nPRETTY_NAME=\"EndeavourOS\"\nID_LIKE=arch\n";
    const JAVA_OUTPUT: &str =
        "openjdk version \"21.0.4\" 2024-07-16\nOpenJDK Runtime Environment (build 21.0.4+7)\n";
    const ADB_OUTPUT: &str = "Android Debug Bridge version 1.0.41\nVersion 35.0.2-12147458\n";
    const FASTBOOT_OUTPUT: &str = "fastboot version 35.0.2-12147458\n";

    #[test]
    fn builds_a_full_report_from_mocked_system() {
        let fs = MockFileSystem::new()
            .with_file("/etc/os-release", OS_RELEASE)
            .with_file("/proc/sys/kernel/osrelease", "6.12.4-arch1-1\n")
            .with_file("/opt/jdk/bin/java", "")
            .with_file("/opt/android/platform-tools/adb", "")
            .with_file("/usr/bin/fastboot", "");
        let env = MockEnvironment::new()
            .with_var("HOME", "/home/alice")
            .with_var("SHELL", "/usr/bin/zsh")
            .with_var("XDG_CURRENT_DESKTOP", "KDE")
            .with_var("XDG_SESSION_TYPE", "wayland")
            .with_var("JAVA_HOME", "/opt/jdk")
            .with_var("ANDROID_HOME", "/opt/android")
            .with_path(vec![PathBuf::from("/usr/bin")]);
        let process = MockProcess::new()
            .with_response("/opt/jdk/bin/java", JAVA_OUTPUT, "", Some(0))
            .with_response("/opt/android/platform-tools/adb", ADB_OUTPUT, "", Some(0))
            .with_response("/usr/bin/fastboot", FASTBOOT_OUTPUT, "", Some(0));
        let platform = Platform {
            family: OperatingSystemFamily::Linux,
            architecture: "x86_64".to_string(),
        };
        let context = DetectionContext {
            fs: &fs,
            env: &env,
            process: &process,
            platform: &platform,
        };

        let report = detect_system_with(&context);

        assert_eq!(report.operating_system.name, "Linux");
        assert_eq!(
            report
                .operating_system
                .distribution
                .as_ref()
                .and_then(|distro| distro.id.as_deref()),
            Some("endeavouros")
        );
        assert_eq!(report.desktop_environment.name.as_deref(), Some("KDE"));
        assert_eq!(report.shell.name.as_deref(), Some("zsh"));
        assert_eq!(report.java.installations.len(), 1);
        assert_eq!(report.java.installations[0].major_version, Some(21));
        assert_eq!(report.android_sdk.locations.len(), 1);
        assert_eq!(report.android_sdk.locations[0].status, SdkPathStatus::Valid);
        assert!(report.android_sdk.locations[0].adb);
        assert!(report.platform_tools.adb.found);
        assert!(report.platform_tools.fastboot.found);
        assert!(!report.environment.path.has_adb);
        assert!(report.environment.path.has_fastboot);
    }

    #[test]
    fn serializes_report_with_camel_case_fields() {
        let fs = MockFileSystem::new();
        let env = MockEnvironment::new();
        let process = MockProcess::new();
        let platform = Platform {
            family: OperatingSystemFamily::Linux,
            architecture: "x86_64".to_string(),
        };
        let context = DetectionContext {
            fs: &fs,
            env: &env,
            process: &process,
            platform: &platform,
        };

        let report = detect_system_with(&context);
        let value = serde_json::to_value(&report).expect("report should serialize");

        assert!(value.get("operatingSystem").is_some());
        assert!(value.get("desktopEnvironment").is_some());
        assert!(value.get("platformTools").is_some());
        assert!(value.get("androidSdk").is_some());
        assert!(value["operatingSystem"].get("kernelVersion").is_some());
        assert!(value["platformTools"]["adb"].get("executable").is_some());
        let round_trip: SystemReport =
            serde_json::from_value(value).expect("report should deserialize");
        assert_eq!(round_trip, report);
    }

    #[test]
    fn handles_empty_unknown_system_without_panicking() {
        let fs = MockFileSystem::new();
        let env = MockEnvironment::new();
        let process = MockProcess::new();
        let platform = Platform {
            family: OperatingSystemFamily::Unknown,
            architecture: "mips64".to_string(),
        };
        let context = DetectionContext {
            fs: &fs,
            env: &env,
            process: &process,
            platform: &platform,
        };

        let report = detect_system_with(&context);

        assert_eq!(
            report.operating_system.family,
            OperatingSystemFamily::Unknown
        );
        assert!(report.java.installations.is_empty());
        assert!(report.android_sdk.locations.is_empty());
        assert!(!report.platform_tools.adb.found);
        assert!(!report.platform_tools.fastboot.found);
    }
}
