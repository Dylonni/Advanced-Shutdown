use tauri::{Emitter, State, Window};
use std::process::Command;
use crate::AppState; 

#[tauri::command]
pub async fn start_download_monitoring(window: Window, state: State<'_, AppState>, path: String) -> Result<(), String> {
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

#[tauri::command]
pub fn stop_download_monitoring(state: State<'_, AppState>) -> Result<(), String> {
    let mut task_guard = state.monitor_task.lock().unwrap();
    if let Some(task) = task_guard.take() {
        task.abort(); 
    }
    let _ = Command::new("shutdown").args(["/a"]).output();
    Ok(())
}