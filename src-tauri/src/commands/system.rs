use std::process::Command;

#[tauri::command]
pub fn system_action(action: String, time_seconds: u64) -> Result<String, String> {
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