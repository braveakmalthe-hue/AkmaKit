use crate::detection::{self, SystemReport};

/// Run read-only system detection on a blocking worker thread.
#[tauri::command]
pub async fn get_system_report() -> Result<SystemReport, String> {
    tauri::async_runtime::spawn_blocking(detection::detect_system)
        .await
        .map_err(|error| format!("System detection failed: {error}"))
}

#[cfg(test)]
mod tests {
    use super::get_system_report;
    use crate::detection::SystemReport;

    #[test]
    fn responds_over_tauri_ipc() {
        let app = tauri::test::mock_builder()
            .invoke_handler(tauri::generate_handler![get_system_report])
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
                cmd: "get_system_report".into(),
                callback: tauri::ipc::CallbackFn(0),
                error: tauri::ipc::CallbackFn(1),
                url: url.parse().expect("test URL should parse"),
                body: tauri::ipc::InvokeBody::default(),
                headers: Default::default(),
                invoke_key: tauri::test::INVOKE_KEY.to_string(),
            },
        )
        .expect("get_system_report should succeed");
        let report = response
            .deserialize::<SystemReport>()
            .expect("response should deserialize to SystemReport");

        assert!(!report.operating_system.architecture.is_empty());
    }
}
