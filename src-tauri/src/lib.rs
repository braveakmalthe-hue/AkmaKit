mod commands;

pub fn run() {
    let result = tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![commands::app_info::get_app_info])
        .run(tauri::generate_context!());

    if let Err(error) = result {
        eprintln!("Failed to start AkmaKit: {error}");
        std::process::exit(1);
    }
}
