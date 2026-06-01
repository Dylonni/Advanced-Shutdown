use tauri::{Emitter, Manager, State, Window};
use std::sync::Mutex;
use tokio::task::JoinHandle;
use std::process::Command;

// ----------------------------------------------------
// ÉTAT GLOBAL DE L'APPLICATION
// ----------------------------------------------------
struct AppState {
    monitor_task: Mutex<Option<JoinHandle<()>>>,
}

// ----------------------------------------------------
// COMMANDE 1 : ACTION SYSTÈME (Manuel)
// ----------------------------------------------------
#[tauri::command]
fn system_action(action: String, time_seconds: u64) -> Result<String, String> {
    let mut cmd = Command::new("shutdown");

    match action.as_str() {
        "shutdown" => {
            if time_seconds > 0 {
                cmd.args(["/s", "/t", &time_seconds.to_string()]);
            } else {
                cmd.args(["/s", "/t", "0"]);
            }
        }
        "restart" => {
            cmd.args(["/r", "/t", "0"]);
        }
        "hibernate" => {
            cmd.args(["/h"]);
        }
        "cancel" => {
            cmd.args(["/a"]);
        }
        _ => return Err("Action non reconnue".into()),
    }

    match cmd.output() {
        Ok(_) => {
            if action == "cancel" {
                Ok("L'arrêt planifié a été annulé.".into())
            } else if time_seconds > 0 {
                Ok(format!("Le PC s'éteindra dans {} secondes.", time_seconds))
            } else {
                Ok("Commande envoyée.".into())
            }
        }
        Err(e) => Err(format!("Erreur système : {}", e)),
    }
}

// ----------------------------------------------------
// COMMANDE 2 : DÉMARRER LA SURVEILLANCE MULTI-FICHIERS
// ----------------------------------------------------
#[tauri::command]
async fn start_download_monitoring(window: Window, state: State<'_, AppState>, path: String) -> Result<(), String> {
    let mut task_guard = state.monitor_task.lock().unwrap();

    if let Some(task) = task_guard.take() {
        task.abort();
    }

    let path_clone = path.clone();

    let new_task = tokio::spawn(async move {
        let mut was_downloading = false;

        loop {
            let mut active_downloads_count = 0;
            let mut total_download_size: u64 = 0;
            let mut last_file_name = String::new();

            // Scanner le dossier
            if let Ok(entries) = std::fs::read_dir(&path_clone) {
                for entry in entries.flatten() {
                    let file_path = entry.path();
                    
                    if let Some(ext) = file_path.extension().and_then(|e| e.to_str()) {
                        if ext == "crdownload" || ext == "part" || ext == "opdownload" {
                            active_downloads_count += 1;
                            if let Ok(metadata) = std::fs::metadata(&file_path) {
                                total_download_size += metadata.len();
                                last_file_name = file_path
                                    .file_name()
                                    .unwrap_or_default()
                                    .to_string_lossy()
                                    .to_string();
                            }
                        }
                    }
                }
            }

            if active_downloads_count > 0 {
                was_downloading = true;
                
                let size_mb = total_download_size as f64 / 1_048_576.0;
                
                let message = if active_downloads_count == 1 {
                    format!("{} : {:.1} Mo", last_file_name, size_mb)
                } else {
                    format!("{} fichiers en cours... (Total : {:.1} Mo)", active_downloads_count, size_mb)
                };
                
                let _ = window.emit("download_status", message);
                
            } else if was_downloading {
                let _ = window.emit("download_finished", ());
                let _ = Command::new("shutdown").args(["/s", "/t", "300"]).output();
                break;
            }

            tokio::time::sleep(std::time::Duration::from_secs(1)).await;
        }
    });

    *task_guard = Some(new_task);
    Ok(())
}

// ----------------------------------------------------
// COMMANDE 3 : ARRÊTER LA SURVEILLANCE
// ----------------------------------------------------
#[tauri::command]
fn stop_download_monitoring(state: State<'_, AppState>) -> Result<(), String> {
    let mut task_guard = state.monitor_task.lock().unwrap();
    if let Some(task) = task_guard.take() {
        task.abort(); 
    }
    let _ = Command::new("shutdown").args(["/a"]).output();
    Ok(())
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
            system_action,
            start_download_monitoring,
            stop_download_monitoring
        ])
        .run(tauri::generate_context!())
        .expect("Erreur lors du démarrage de l'application Tauri");
}