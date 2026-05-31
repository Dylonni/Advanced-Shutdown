use std::process::Command;

#[tauri::command]
fn system_action(action: &str, time_seconds: u32) -> Result<String, String> {
    let mut cmd = Command::new("shutdown");

    match action {
        "shutdown" => {
            cmd.args(["-s", "-t", &time_seconds.to_string()]);
        }
        "restart" => {
            cmd.args(["-r", "-t", "0"]); // Redémarre immédiatement
        }
        "hibernate" => {
            cmd.arg("-h"); // Met en veille prolongée
        }
        "cancel" => {
            cmd.arg("-a"); // Annule un arrêt programmé
        }
        _ => return Err("Action système inconnue".into()),
    }

    match cmd.output() {
        Ok(_) => Ok(format!("Commande '{}' envoyée avec succès.", action)),
        Err(e) => Err(format!("Impossible d'exécuter la commande : {}", e)),
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![system_action])
        .run(tauri::generate_context!())
        .expect("Erreur lors du lancement de l'application Tauri");
}