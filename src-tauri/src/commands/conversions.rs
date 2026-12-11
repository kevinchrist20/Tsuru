use crate::services::conversions::{csv, xml, yaml};

#[tauri::command]
pub fn yaml_to_json(input: &str) -> Result<String, String> {
    yaml::yaml_to_json(input)
}

#[tauri::command]
pub fn json_to_yaml(input: &str) -> Result<String, String> {
    yaml::json_to_yaml(input)
}

#[tauri::command]
pub fn json_to_xml(input: &str, root: &str) -> Result<String, String> {
    xml::json_to_xml(input, root)
}

#[tauri::command]
pub fn xml_to_json(input: &str) -> Result<String, String> {
    xml::xml_to_json(input)
}

#[tauri::command]
pub fn csv_to_json(input: &str, delimiter: &str) -> Result<String, String> {
    csv::csv_to_json(input, delimiter)
}

#[tauri::command]
pub fn json_to_csv(input: &str, delimiter: &str) -> Result<String, String> {
    csv::json_to_csv(input, delimiter)
}
