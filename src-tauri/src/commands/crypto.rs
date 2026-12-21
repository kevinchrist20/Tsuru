use tauri::AppHandle;
use tauri_plugin_dialog::DialogExt;

use crate::services::crypto::hash;
use crate::services::crypto::hmac;
use crate::services::crypto::password::{self, PasswordResult};

#[tauri::command]
pub fn hash_text(input: &str, algorithm: &str, encoding: &str) -> Result<String, String> {
    hash::hash_text(input, algorithm, encoding)
}

#[tauri::command]
pub async fn hash_file(
    path: String,
    algorithm: String,
    encoding: String,
) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || hash::hash_file(&path, &algorithm, &encoding))
        .await
        .map_err(|error| format!("Could not complete the hash: {error}"))?
}

#[tauri::command]
pub fn hmac_text(
    input: &str,
    key: &str,
    algorithm: &str,
    encoding: &str,
) -> Result<String, String> {
    hmac::hmac_text(input, key, algorithm, encoding)
}

#[tauri::command]
pub async fn hmac_file(
    path: String,
    key: String,
    algorithm: String,
    encoding: String,
) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || {
        hmac::hmac_file(&path, &key, &algorithm, &encoding)
    })
    .await
    .map_err(|error| format!("Could not complete the HMAC: {error}"))?
}

#[tauri::command]
pub fn generate_password(
    length: u8,
    lowercase: bool,
    uppercase: bool,
    digits: bool,
    symbols: bool,
    exclude_ambiguous: bool,
) -> Result<PasswordResult, String> {
    password::generate_password(
        length,
        lowercase,
        uppercase,
        digits,
        symbols,
        exclude_ambiguous,
    )
}

#[tauri::command]
pub async fn pick_file(app: AppHandle) -> Result<String, String> {
    let selected =
        tauri::async_runtime::spawn_blocking(move || app.dialog().file().blocking_pick_file())
            .await
            .map_err(|error| format!("Could not open the file dialog: {error}"))?;

    match selected {
        Some(path) => {
            let path = path
                .into_path()
                .map_err(|error| format!("Could not read the selected path: {error}"))?;
            Ok(path.to_string_lossy().into_owned())
        }
        None => Ok(String::new()),
    }
}
