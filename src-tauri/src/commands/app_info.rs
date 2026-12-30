use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Runtime};
use tokio::sync::OnceCell;

/// Application metadata returned to the frontend over Tauri IPC.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppInfo {
    pub name: String,
    pub version: String,
}

static APP_INFO: OnceCell<AppInfo> = OnceCell::const_new();

async fn resolve_app_info<R: Runtime>(app: &AppHandle<R>) -> AppInfo {
    let package_info = app.package_info();

    AppInfo::new(package_info.name.clone(), package_info.version.to_string())
}

impl AppInfo {
    fn new(name: String, version: String) -> Self {
        Self { name, version }
    }
}

/// Return the application name and version from Tauri's package metadata.
#[tauri::command]
pub async fn get_app_info<R: Runtime>(app: AppHandle<R>) -> AppInfo {
    APP_INFO
        .get_or_init(|| resolve_app_info(&app))
        .await
        .clone()
}

#[cfg(test)]
mod tests {
    use super::{get_app_info, AppInfo};

    #[test]
    fn serializes_name_and_version() {
        let info = AppInfo::new("AkmaKit".to_string(), "0.1.0".to_string());
        let value = serde_json::to_value(info).expect("app info should serialize");

        assert_eq!(value["name"], "AkmaKit");
        assert_eq!(value["version"], "0.1.0");
    }

    #[test]
    fn responds_over_tauri_ipc() {
        let app = tauri::test::mock_builder()
            .invoke_handler(tauri::generate_handler![get_app_info])
            .build(tauri::generate_context!())
            .expect("mock app should build");
        let webview = tauri::WebviewWindowBuilder::new(&app, "main", Default::default())
            .build()
            .expect("test webview should build");
        let url = if cfg!(any(windows, target_os = "android")) {
            "http://tauri.localhost"
        } else {
            "tauri://localhost"
        };

        let response = tauri::test::get_ipc_response(
            &webview,
            tauri::webview::InvokeRequest {
                cmd: "get_app_info".into(),
                callback: tauri::ipc::CallbackFn(0),
                error: tauri::ipc::CallbackFn(1),
                url: url.parse().expect("test URL should parse"),
                body: tauri::ipc::InvokeBody::default(),
                headers: Default::default(),
                invoke_key: tauri::test::INVOKE_KEY.to_string(),
            },
        )
        .expect("get_app_info should succeed");
        let info = response
            .deserialize::<AppInfo>()
            .expect("response should deserialize to AppInfo");

        assert_eq!(info.name, "AkmaKit");
        assert_eq!(info.version, "0.1.0");
    }
}
