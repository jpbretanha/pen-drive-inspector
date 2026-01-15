mod commands;

use commands::{cancel_test, get_drive_info, list_drives, start_test};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .invoke_handler(tauri::generate_handler![
            list_drives,
            get_drive_info,
            start_test,
            cancel_test
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
