use std::collections::HashSet;

use csv::{ReaderBuilder, Terminator, WriterBuilder};
use serde_json::{Map, Value};

/// Convert CSV text to a JSON array of objects using the header row as keys.
pub fn csv_to_json(input: &str, delimiter: &str) -> Result<String, String> {
    let delimiter = delimiter_byte(delimiter)?;
    let input = input.strip_prefix('\u{feff}').unwrap_or(input);
    let mut reader = ReaderBuilder::new()
        .delimiter(delimiter)
        .flexible(false)
        .from_reader(input.as_bytes());
    let headers = reader
        .headers()
        .map_err(|error| format!("Invalid CSV header: {error}"))?
        .clone();

    if headers.is_empty() {
        return Err("CSV must include a header row.".to_string());
    }

    let mut seen = HashSet::new();

    for header in headers.iter() {
        if header.trim().is_empty() {
            return Err("CSV headers cannot be empty.".to_string());
        }

        if !seen.insert(header.to_string()) {
            return Err(format!("Duplicate CSV header: `{header}`."));
        }
    }

    let mut rows = Vec::new();

    for (index, record) in reader.records().enumerate() {
        let record =
            record.map_err(|error| format!("Invalid CSV on row {}: {error}", index + 2))?;
        let mut object = Map::new();

        for (header, value) in headers.iter().zip(record.iter()) {
            object.insert(header.to_string(), Value::String(value.to_string()));
        }

        rows.push(Value::Object(object));
    }

    serde_json::to_string_pretty(&Value::Array(rows))
        .map_err(|error| format!("Could not write JSON: {error}"))
}

/// Convert a JSON array of objects (or primitives) to CSV.
pub fn json_to_csv(input: &str, delimiter: &str) -> Result<String, String> {
    let delimiter = delimiter_byte(delimiter)?;
    let value: Value =
        serde_json::from_str(input).map_err(|error| format!("Invalid JSON: {error}"))?;
    let rows = match value {
        Value::Array(rows) if !rows.is_empty() => rows,
        Value::Array(_) => return Err("Expected a non-empty JSON array.".to_string()),
        _ => return Err("Expected a JSON array of objects.".to_string()),
    };

    let all_objects = rows.iter().all(Value::is_object);
    let all_primitives = rows
        .iter()
        .all(|value| !value.is_object() && !value.is_array());

    if !all_objects && !all_primitives {
        return Err("Expected an array of objects, or an array of primitive values.".to_string());
    }

    let mut writer = WriterBuilder::new()
        .delimiter(delimiter)
        .terminator(Terminator::Any(b'\n'))
        .from_writer(Vec::new());

    if all_objects {
        let mut headers = Vec::new();
        let mut seen = HashSet::new();

        for row in &rows {
            for key in row.as_object().expect("all rows are objects").keys() {
                if seen.insert(key.clone()) {
                    headers.push(key.clone());
                }
            }
        }

        if headers.is_empty() {
            return Err("The JSON objects have no properties to write as columns.".to_string());
        }

        writer
            .write_record(headers.iter().map(String::as_str))
            .map_err(|error| format!("Could not write CSV header: {error}"))?;

        for row in &rows {
            let object = row.as_object().expect("all rows are objects");
            let record: Vec<String> = headers
                .iter()
                .map(|header| object.get(header).map(cell_value).unwrap_or_default())
                .collect();

            writer
                .write_record(record.iter().map(String::as_str))
                .map_err(|error| format!("Could not write CSV row: {error}"))?;
        }
    } else {
        writer
            .write_record(["value"])
            .map_err(|error| format!("Could not write CSV header: {error}"))?;

        for row in &rows {
            writer
                .write_record([cell_value(row)])
                .map_err(|error| format!("Could not write CSV row: {error}"))?;
        }
    }

    let bytes = writer
        .into_inner()
        .map_err(|error| format!("Could not write CSV: {error}"))?;

    String::from_utf8(bytes).map_err(|error| format!("CSV output is not valid UTF-8: {error}"))
}

fn cell_value(value: &Value) -> String {
    match value {
        Value::String(value) => value.clone(),
        Value::Null => String::new(),
        Value::Bool(value) => value.to_string(),
        Value::Number(value) => value.to_string(),
        Value::Array(_) | Value::Object(_) => serde_json::to_string(value).unwrap_or_default(),
    }
}

fn delimiter_byte(delimiter: &str) -> Result<u8, String> {
    match delimiter {
        "," | "comma" => Ok(b','),
        ";" | "semicolon" => Ok(b';'),
        "\t" | "tab" => Ok(b'\t'),
        other => Err(format!("Unsupported delimiter `{other}`.")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_csv_to_json_objects() {
        let csv = "name,role\nAda,admin\nGrace,developer\n";
        let json = csv_to_json(csv, "comma").unwrap();
        let value: Value = serde_json::from_str(&json).unwrap();

        assert_eq!(value[0]["name"], "Ada");
        assert_eq!(value[0]["role"], "admin");
        assert_eq!(value[1]["name"], "Grace");
    }

    #[test]
    fn handles_quoted_fields() {
        let csv = "name,note\nAda,\"hello, world\"\nGrace,\"line one\nline two\"\n";
        let json = csv_to_json(csv, "comma").unwrap();
        let value: Value = serde_json::from_str(&json).unwrap();

        assert_eq!(value[0]["note"], "hello, world");
        assert_eq!(value[1]["note"], "line one\nline two");
    }

    #[test]
    fn supports_other_delimiters() {
        let json = csv_to_json("name;role\nAda;admin\n", "semicolon").unwrap();
        let value: Value = serde_json::from_str(&json).unwrap();
        assert_eq!(value[0]["role"], "admin");

        let json = csv_to_json("name\trole\nAda\tadmin\n", "tab").unwrap();
        let value: Value = serde_json::from_str(&json).unwrap();
        assert_eq!(value[0]["name"], "Ada");
    }

    #[test]
    fn rejects_inconsistent_rows() {
        let error = csv_to_json("a,b\n1\n", "comma").unwrap_err();

        assert!(error.contains("Invalid CSV on row 2"));
    }

    #[test]
    fn rejects_duplicate_headers() {
        let error = csv_to_json("a,a\n1,2\n", "comma").unwrap_err();

        assert!(error.contains("Duplicate CSV header"));
    }

    #[test]
    fn rejects_empty_headers() {
        let error = csv_to_json("a,\n1,2\n", "comma").unwrap_err();

        assert!(error.contains("headers cannot be empty"));
    }

    #[test]
    fn rejects_empty_csv() {
        let error = csv_to_json("", "comma").unwrap_err();

        assert!(error.contains("header row"));
    }

    #[test]
    fn converts_json_objects_to_csv() {
        let json = r#"[{"name":"Ada","role":"admin"},{"name":"Grace","role":"developer"}]"#;
        let csv = json_to_csv(json, "comma").unwrap();

        assert_eq!(csv, "name,role\nAda,admin\nGrace,developer\n");
    }

    #[test]
    fn unions_columns_and_serializes_nested_values() {
        let json = r#"[{"name":"Ada","meta":{"active":true}},{"name":"Grace","tags":["a","b"]}]"#;
        let csv = json_to_csv(json, "comma").unwrap();

        assert!(csv.starts_with("name,meta,tags\n"));
        assert!(csv.contains(r#""{""active"":true}""#));
        assert!(csv.contains(r#""[""a"",""b""]""#));
    }

    #[test]
    fn converts_primitive_arrays_to_a_value_column() {
        let csv = json_to_csv(r#"[1,"two",true,null]"#, "comma").unwrap();

        assert_eq!(csv, "value\n1\ntwo\ntrue\n\"\"\n");
    }

    #[test]
    fn round_trips_object_rows_as_strings() {
        let json = r#"[{"name":"Ada","active":"true"},{"name":"Grace","active":"false"}]"#;
        let csv = json_to_csv(json, "comma").unwrap();
        let round_tripped = csv_to_json(&csv, "comma").unwrap();
        let value: Value = serde_json::from_str(&round_tripped).unwrap();

        assert_eq!(value[0]["name"], "Ada");
        assert_eq!(value[1]["active"], "false");
    }

    #[test]
    fn rejects_empty_json_arrays() {
        let error = json_to_csv("[]", "comma").unwrap_err();

        assert!(error.contains("non-empty JSON array"));
    }

    #[test]
    fn rejects_mixed_json_arrays() {
        let error = json_to_csv(r#"[{"a":1},2]"#, "comma").unwrap_err();

        assert!(error.contains("array of objects"));
    }

    #[test]
    fn rejects_objects_without_properties() {
        let error = json_to_csv("[{},{}]", "comma").unwrap_err();

        assert!(error.contains("no properties"));
    }

    #[test]
    fn rejects_invalid_json() {
        let error = json_to_csv("{", "comma").unwrap_err();

        assert!(error.contains("Invalid JSON"));
    }
}
