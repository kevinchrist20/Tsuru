use crate::services::json;

#[tauri::command]
pub fn format_json(input: &str, indent: u8) -> Result<String, String> {
    json::format(input, indent)
}

#[tauri::command]
pub fn minify_json(input: &str) -> Result<String, String> {
    json::minify(input)
}
