use crate::services::json;
use crate::services::json_diff::{self, JsonDiffResult};

#[tauri::command]
pub fn format_json(input: &str, indent: u8) -> Result<String, String> {
    json::format(input, indent)
}

#[tauri::command]
pub fn minify_json(input: &str) -> Result<String, String> {
    json::minify(input)
}

#[tauri::command]
pub fn diff_json(
    left: &str,
    right: &str,
    ignore_array_order: bool,
) -> Result<JsonDiffResult, String> {
    json_diff::diff(left, right, ignore_array_order)
}
