use serde::Serialize;
use serde_json::ser::{PrettyFormatter, Serializer};
use serde_json::Value;

/// Pretty-print JSON with two or four spaces, preserving object key order.
pub fn format(input: &str, indent: u8) -> Result<String, String> {
    let value = parse(input)?;
    let width = match indent {
        2 => 2,
        4 => 4,
        _ => return Err("Indent width must be 2 or 4 spaces.".to_string()),
    };

    let indent = vec![b' '; width];
    let formatter = PrettyFormatter::with_indent(&indent);
    let mut buffer = Vec::new();
    let mut serializer = Serializer::with_formatter(&mut buffer, formatter);

    value
        .serialize(&mut serializer)
        .map_err(|error| format!("Could not format the JSON: {error}"))?;

    String::from_utf8(buffer).map_err(|error| format!("Formatted JSON is not valid UTF-8: {error}"))
}

/// Compact JSON onto a single line, preserving object key order.
pub fn minify(input: &str) -> Result<String, String> {
    let value = parse(input)?;

    serde_json::to_string(&value).map_err(|error| format!("Could not minify the JSON: {error}"))
}

fn parse(input: &str) -> Result<Value, String> {
    serde_json::from_str(input).map_err(|error| format!("Invalid JSON: {error}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_nested_json_with_two_spaces() {
        let input =
            r#"{"name":"Tsuru","tags":["json",true,null],"nested":{"count":2}}"#;
        let output = format(input, 2).unwrap();

        assert_eq!(
            output,
            "{\n  \"name\": \"Tsuru\",\n  \"tags\": [\n    \"json\",\n    true,\n    null\n  ],\n  \"nested\": {\n    \"count\": 2\n  }\n}"
        );
    }

    #[test]
    fn formats_with_four_spaces() {
        let output = format("{\"a\":[1,2]}", 4).unwrap();

        assert_eq!(output, "{\n    \"a\": [\n        1,\n        2\n    ]\n}");
        assert!(output.contains("\n    \"a\""));
        assert!(output.contains("\n        1"));
    }

    #[test]
    fn preserves_object_key_order() {
        let output = format(r#"{"z":1,"a":2,"m":3}"#, 2).unwrap();

        let z = output.find("\"z\"").unwrap();
        let a = output.find("\"a\"").unwrap();
        let m = output.find("\"m\"").unwrap();

        assert!(z < a && a < m);
    }

    #[test]
    fn rejects_unsupported_indent() {
        let error = format("{}", 3).unwrap_err();

        assert!(error.contains("2 or 4"));
    }

    #[test]
    fn minifies_whitespace_and_preserves_values() {
        let input = "{\n  \"name\": \"Tsuru\",\n  \"tags\": [\"json\", true, null]\n}";
        let output = minify(input).unwrap();

        assert_eq!(output, r#"{"name":"Tsuru","tags":["json",true,null]}"#);
        assert!(!output.contains('\n'));
    }

    #[test]
    fn minifies_preserving_key_order() {
        let output = minify(r#"{"z":1,"a":2}"#).unwrap();

        assert_eq!(output, r#"{"z":1,"a":2}"#);
    }

    #[test]
    fn reports_invalid_json_with_a_location() {
        let error = format(r#"{"a": }"#, 2).unwrap_err();

        assert!(error.starts_with("Invalid JSON:"));
        assert!(error.contains("line 1 column"));
    }

    #[test]
    fn keeps_unicode_readable() {
        let output = format(r#"{"greeting":"こんにちは"}"#, 2).unwrap();

        assert!(output.contains("こんにちは"));
    }

    #[test]
    fn keeps_large_numbers_exact() {
        let output = format(r#"{"id":123456789012345678901234567890}"#, 2).unwrap();

        assert!(output.contains("123456789012345678901234567890"));
    }

    #[test]
    fn formats_empty_containers_and_scalars() {
        assert_eq!(format("{}", 2).unwrap(), "{}");
        assert_eq!(format("[]", 2).unwrap(), "[]");
        assert_eq!(format("42", 2).unwrap(), "42");
        assert_eq!(format("null", 2).unwrap(), "null");
    }

    #[test]
    fn minifies_top_level_arrays() {
        let output = minify("[1, 2, {\"a\": \"b\"}]").unwrap();

        assert_eq!(output, r#"[1,2,{"a":"b"}]"#);
    }
}
