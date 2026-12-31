use serde::{Deserialize, Serialize};

use crate::detection::environment::Environment;
use crate::detection::issue::DetectionIssue;
use crate::detection::operating_system::OperatingSystemFamily;

/// Desktop session information. Fields stay `None` when the environment is unknown
/// or when the platform does not use Linux desktop session variables.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopEnvironmentInfo {
    pub name: Option<String>,
    pub session_type: Option<String>,
    pub desktop_session: Option<String>,
    pub display_server: Option<String>,
    pub source: Option<String>,
    pub issues: Vec<DetectionIssue>,
}

fn clean(value: Option<String>) -> Option<String> {
    value
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
}

/// Detect the Linux desktop environment and session from standard variables.
pub fn detect(env: &dyn Environment, family: OperatingSystemFamily) -> DesktopEnvironmentInfo {
    if family != OperatingSystemFamily::Linux {
        return DesktopEnvironmentInfo {
            name: None,
            session_type: None,
            desktop_session: None,
            display_server: None,
            source: None,
            issues: vec![],
        };
    }

    let xdg_current_desktop = clean(env.var("XDG_CURRENT_DESKTOP"));
    let desktop_session = clean(env.var("DESKTOP_SESSION"));
    let session_type = clean(env.var("XDG_SESSION_TYPE")).map(|value| value.to_ascii_lowercase());

    let (name, source) = match (&xdg_current_desktop, &desktop_session) {
        (Some(value), _) => (Some(value.clone()), Some("XDG_CURRENT_DESKTOP".to_string())),
        (None, Some(value)) => (Some(value.clone()), Some("DESKTOP_SESSION".to_string())),
        (None, None) => (None, None),
    };

    let display_server = if env.var("WAYLAND_DISPLAY").is_some() {
        Some("wayland".to_string())
    } else if env.var("DISPLAY").is_some() {
        Some("x11".to_string())
    } else {
        match session_type.as_deref() {
            Some("wayland") => Some("wayland".to_string()),
            Some("x11") => Some("x11".to_string()),
            _ => None,
        }
    };

    let mut issues = Vec::new();
    if name.is_none() && session_type.is_none() && display_server.is_none() {
        issues.push(DetectionIssue::info(
            "No Linux desktop session was detected. This is normal in a headless or SSH session.",
        ));
    } else if name.is_none() {
        issues.push(DetectionIssue::info(
            "A session type was detected, but the desktop environment name is unknown.",
        ));
    }

    DesktopEnvironmentInfo {
        name,
        session_type,
        desktop_session,
        display_server,
        source,
        issues,
    }
}

#[cfg(test)]
mod tests {
    use super::detect;
    use crate::detection::environment::MockEnvironment;
    use crate::detection::operating_system::OperatingSystemFamily;

    #[test]
    fn reports_wayland_gnome_session() {
        let env = MockEnvironment::new()
            .with_var("XDG_CURRENT_DESKTOP", "ubuntu:GNOME")
            .with_var("XDG_SESSION_TYPE", "wayland")
            .with_var("DESKTOP_SESSION", "ubuntu")
            .with_var("WAYLAND_DISPLAY", "wayland-0");

        let info = detect(&env, OperatingSystemFamily::Linux);

        assert_eq!(info.name.as_deref(), Some("ubuntu:GNOME"));
        assert_eq!(info.source.as_deref(), Some("XDG_CURRENT_DESKTOP"));
        assert_eq!(info.session_type.as_deref(), Some("wayland"));
        assert_eq!(info.desktop_session.as_deref(), Some("ubuntu"));
        assert_eq!(info.display_server.as_deref(), Some("wayland"));
        assert!(info.issues.is_empty());
    }

    #[test]
    fn reports_x11_session_from_display_variable() {
        let env = MockEnvironment::new()
            .with_var("DESKTOP_SESSION", "plasma")
            .with_var("DISPLAY", ":0");

        let info = detect(&env, OperatingSystemFamily::Linux);

        assert_eq!(info.name.as_deref(), Some("plasma"));
        assert_eq!(info.source.as_deref(), Some("DESKTOP_SESSION"));
        assert_eq!(info.display_server.as_deref(), Some("x11"));
    }

    #[test]
    fn reports_headless_session_without_fabricating_a_name() {
        let env = MockEnvironment::new();

        let info = detect(&env, OperatingSystemFamily::Linux);

        assert_eq!(info.name, None);
        assert_eq!(info.session_type, None);
        assert_eq!(info.display_server, None);
        assert_eq!(info.issues.len(), 1);
    }

    #[test]
    fn desktop_detection_is_not_applicable_on_other_platforms() {
        let env = MockEnvironment::new().with_var("XDG_CURRENT_DESKTOP", "GNOME");

        let info = detect(&env, OperatingSystemFamily::Windows);

        assert_eq!(info.name, None);
        assert!(info.issues.is_empty());
    }
}
