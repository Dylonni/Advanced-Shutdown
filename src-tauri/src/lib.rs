pub mod commands;

use std::sync::Mutex;
use tauri::Manager;
use tokio::task::JoinHandle;

// ----------------------------------------------------
// ÉTAT GLOBAL DE L'APPLICATION
// ----------------------------------------------------
pub struct AppState {
    pub monitor_task: Mutex<Option<JoinHandle<()>>>,
}

// ----------------------------------------------------
// INITIALISATION DE LA LIBRAIRIE
// ----------------------------------------------------
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            let _ = app.get_webview_window("main").expect("no main window").set_focus();
        }))
        .manage(AppState {
            monitor_task: Mutex::new(None),
        })
        .invoke_handler(tauri::generate_handler![
            commands::system::system_action,
            commands::monitor::start_download_monitoring,
            commands::monitor::stop_download_monitoring
        ])
        .run(tauri::generate_context!())
        .expect("Erreur lors du démarrage de l'application Tauri");
}