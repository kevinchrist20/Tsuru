mod commands;
mod services;

use commands::{conversions, crypto, encoders, generators, json, security};
use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_process::init())
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let window = app.get_webview_window("main").unwrap();
            #[cfg(target_os = "macos")]
            window
                .eval(
                    r#"
                window.addEventListener('keydown', (e) => {
                    const isContentEditable = document.activeElement.isContentEditable;
                    if (e.key === 'Backspace' &&
                        !['INPUT', 'TEXTAREA'].includes(document.activeElement.tagName) &&
                        !isContentEditable) {
                        e.preventDefault();
                    }
                });
            "#,
                )
                .unwrap();

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            encoders::encode_base64,
            encoders::decode_base64,
            encoders::encode_url,
            encoders::decode_url,
            encoders::encode_html,
            encoders::decode_html,
            encoders::encode_hex,
            encoders::decode_hex,
            encoders::encode_binary,
            encoders::decode_binary,
            encoders::encode_base32,
            encoders::decode_base32,
            encoders::encode_unicode,
            encoders::decode_unicode,
            encoders::encode_punycode,
            encoders::decode_punycode,
            encoders::encode_quoted_printable,
            encoders::decode_quoted_printable,
            json::format_json,
            json::minify_json,
            json::diff_json,
            conversions::yaml_to_json,
            conversions::json_to_yaml,
            conversions::json_to_xml,
            conversions::xml_to_json,
            conversions::csv_to_json,
            conversions::json_to_csv,
            crypto::hash_text,
            crypto::hash_file,
            crypto::hmac_text,
            crypto::hmac_file,
            crypto::generate_password,
            crypto::pick_file,
            generators::generate_uuid,
            generators::generate_uuids,
            generators::generate_slug,
            security::decode_jwt
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
