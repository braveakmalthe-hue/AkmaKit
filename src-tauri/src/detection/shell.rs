use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::detection::environment::Environment;
use crate::detection::fs::FileSystem;
use crate::detection::issue::DetectionIssue;
use crate::detection::operating_system::OperatingSystemFamily;

/// The user's configured shell where it can be determined.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ShellInfo {
    pub name: Option<String>,
    pub path: Option<String>,
    pub source: Option<String>,
    pub issues: Vec<DetectionIssue>,
}

/// Extract the login shell field for a user from `/etc/passwd` content.
pub fn shell_from_passwd(content: &str, username: &str) -> Option<String> {
    for line in content.lines() {
        let fields: Vec<&str> = line.split(':').collect();
        if fields.len() >= 7 && fields[0] == username {
            let shell = fields[6].trim();
            if !shell.is_empty() && shell != "/usr/sbin/nologin" && shell != "/sbin/nologin" {
                return Some(shell.to_string());
            }
            return None;
        }
    }
    None
}

/// Return a short lower-case shell name from a shell path.
pub fn shell_name(path: &str) -> Option<String> {
    let trimmed = path.trim();
    if trimmed.is_empty() {
        return None;
    }
    let file_name = trimmed.rsplit(['/', '\\']).next().unwrap_or(trimmed);
    let name = file_name.trim_end_matches(".exe").to_ascii_lowercase();
    if name.is_empty() {
        None
    } else {
        Some(name)
    }
}

fn finish(path: Option<String>, source: Option<&str>) -> ShellInfo {
    let name = path.as_deref().and_then(shell_name);
    let issues = if path.is_none() {
        vec![DetectionIssue::info(
            "The configured shell could not be detected from the environment or /etc/passwd.",
        )]
    } else {
        vec![]
    };

    let source = path.as_ref().and(source.map(str::to_string));

    ShellInfo {
        name,
        path,
        source,
        issues,
    }
}

/// Detect the user's configured shell.
pub fn detect(
    fs: &dyn FileSystem,
    env: &dyn Environment,
    family: OperatingSystemFamily,
) -> ShellInfo {
    if family == OperatingSystemFamily::Windows {
        if let Some(shell) = env.var("SHELL") {
            return finish(Some(shell), Some("SHELL"));
        }
        if let Some(comspec) = env.var("COMSPEC") {
            return finish(Some(comspec), Some("COMSPEC"));
        }
        return finish(None, None);
    }

    if let Some(shell) = env.var("SHELL") {
        return finish(Some(shell), Some("SHELL"));
    }

    if family == OperatingSystemFamily::Linux || family == OperatingSystemFamily::Macos {
        let username = env.var("USER").or_else(|| env.var("LOGNAME"));
        if let Some(username) = username {
            if let Ok(content) = fs.read_to_string(Path::new("/etc/passwd")) {
                if let Some(shell) = shell_from_passwd(&content, &username) {
                    return finish(Some(shell), Some("/etc/passwd"));
                }
            }
        }
    }

    finish(None, None)
}

#[cfg(test)]
mod tests {
    use super::{detect, shell_from_passwd, shell_name};
    use crate::detection::environment::MockEnvironment;
    use crate::detection::fs::MockFileSystem;
    use crate::detection::operating_system::OperatingSystemFamily;

    #[test]
    fn uses_shell_environment_variable() {
        let fs = MockFileSystem::new();
        let env = MockEnvironment::new().with_var("SHELL", "/usr/bin/zsh");

        let info = detect(&fs, &env, OperatingSystemFamily::Linux);

        assert_eq!(info.path.as_deref(), Some("/usr/bin/zsh"));
        assert_eq!(info.name.as_deref(), Some("zsh"));
        assert_eq!(info.source.as_deref(), Some("SHELL"));
        assert!(info.issues.is_empty());
    }

    #[test]
    fn recognizes_bash_fish_and_windows_shells() {
        assert_eq!(shell_name("/bin/bash").as_deref(), Some("bash"));
        assert_eq!(shell_name("/usr/bin/fish").as_deref(), Some("fish"));
        assert_eq!(
            shell_name("C:\\Windows\\System32\\cmd.exe").as_deref(),
            Some("cmd")
        );
        assert_eq!(
            shell_name("C:\\Program Files\\PowerShell\\7\\pwsh.exe").as_deref(),
            Some("pwsh")
        );
        assert_eq!(shell_name("   "), None);
    }

    #[test]
    fn falls_back_to_passwd_entry() {
        let fs = MockFileSystem::new().with_file(
            "/etc/passwd",
            "root:x:0:0:root:/root:/bin/bash\nalice:x:1000:1000:Alice:/home/alice:/usr/bin/fish\n",
        );
        let env = MockEnvironment::new().with_var("USER", "alice");

        let info = detect(&fs, &env, OperatingSystemFamily::Linux);

        assert_eq!(info.path.as_deref(), Some("/usr/bin/fish"));
        assert_eq!(info.name.as_deref(), Some("fish"));
        assert_eq!(info.source.as_deref(), Some("/etc/passwd"));
    }

    #[test]
    fn passwd_parser_rejects_nologin_and_missing_users() {
        let content = "bob:x:1001:1001::/home/bob:/usr/sbin/nologin\n";
        assert_eq!(shell_from_passwd(content, "bob"), None);
        assert_eq!(shell_from_passwd(content, "carol"), None);
        assert_eq!(shell_from_passwd("broken", "bob"), None);
    }

    #[test]
    fn windows_uses_comspec_when_shell_is_missing() {
        let fs = MockFileSystem::new();
        let env = MockEnvironment::new().with_var("COMSPEC", "C:\\Windows\\System32\\cmd.exe");

        let info = detect(&fs, &env, OperatingSystemFamily::Windows);

        assert_eq!(info.name.as_deref(), Some("cmd"));
        assert_eq!(info.source.as_deref(), Some("COMSPEC"));
    }

    #[test]
    fn windows_prefers_shell_for_git_bash() {
        let fs = MockFileSystem::new();
        let env = MockEnvironment::new()
            .with_var("SHELL", "C:\\Program Files\\Git\\bin\\bash.exe")
            .with_var("COMSPEC", "C:\\Windows\\System32\\cmd.exe");

        let info = detect(&fs, &env, OperatingSystemFamily::Windows);

        assert_eq!(info.name.as_deref(), Some("bash"));
        assert_eq!(info.source.as_deref(), Some("SHELL"));
    }

    #[test]
    fn reports_unknown_shell_without_failing() {
        let fs = MockFileSystem::new();
        let env = MockEnvironment::new().with_var("USER", "nobody");

        let info = detect(&fs, &env, OperatingSystemFamily::Linux);

        assert_eq!(info.name, None);
        assert_eq!(info.path, None);
        assert_eq!(info.issues.len(), 1);
    }
}
