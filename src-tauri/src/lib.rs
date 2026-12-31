mod commands;
pub mod core;
pub mod detection;

pub fn run() {
    let result = tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            commands::app_info::get_app_info,
            commands::system_detection::get_system_report
        ])
        .run(tauri::generate_context!());

    if let Err(error) = result {
        eprintln!("Failed to start AkmaKit: {error}");
        std::process::exit(1);
    }
}
