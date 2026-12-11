use serde_json::Value;

/// Convert YAML text to pretty-printed JSON.
pub fn yaml_to_json(input: &str) -> Result<String, String> {
    let value: Value =
        yaml_serde::from_str(input).map_err(|error| format!("Invalid YAML: {error}"))?;

    serde_json::to_string_pretty(&value).map_err(|error| format!("Could not write JSON: {error}"))
}

/// Convert JSON text to YAML.
pub fn json_to_yaml(input: &str) -> Result<String, String> {
    let value: Value =
        serde_json::from_str(input).map_err(|error| format!("Invalid JSON: {error}"))?;

    // Serialize to JSON text first so numbers keep their JSON representation when
    // parsed as YAML. Serializing serde_json::Value directly can leak the internal
    // arbitrary-precision number token into non-JSON serializers.
    let json_text =
        serde_json::to_string(&value).map_err(|error| format!("Could not read JSON: {error}"))?;
    let yaml_value: yaml_serde::Value = yaml_serde::from_str(&json_text)
        .map_err(|error| format!("Could not convert JSON to YAML: {error}"))?;

    yaml_serde::to_string(&yaml_value).map_err(|error| format!("Could not write YAML: {error}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_yaml_to_pretty_json() {
        let yaml = "name: Tsuru\nversion: 1\ntags:\n  - json\n  - yaml\n";
        let json = yaml_to_json(yaml).unwrap();

        assert!(json.contains("\"name\": \"Tsuru\""));
        assert!(json.contains("\"version\": 1"));
        assert!(json.contains("\"tags\": ["));
        assert!(json.contains("\"json\""));
    }

    #[test]
    fn converts_nested_yaml_and_unicode() {
        let yaml = "user:\n  name: こんにちは\n  active: true\n  score: 9.5\n";
        let json = yaml_to_json(yaml).unwrap();

        assert!(json.contains("こんにちは"));
        assert!(json.contains("\"active\": true"));
        assert!(json.contains("\"score\": 9.5"));
    }

    #[test]
    fn converts_json_to_yaml_and_back() {
        let input =
            r#"{"name":"Tsuru","count":3,"enabled":true,"items":[1,2],"nested":{"value":null}}"#;
        let yaml = json_to_yaml(input).unwrap();

        assert!(yaml.contains("name: Tsuru"));
        assert!(yaml.contains("count: 3"));
        assert!(yaml.contains("enabled: true"));

        let json = yaml_to_json(&yaml).unwrap();
        let expected: Value = serde_json::from_str(input).unwrap();
        let actual: Value = serde_json::from_str(&json).unwrap();

        assert_eq!(actual, expected);
    }

    #[test]
    fn preserves_strings_that_look_like_yaml_scalars() {
        let input = r#"{"yes":"true","number":"007"}"#;
        let yaml = json_to_yaml(input).unwrap();
        let json = yaml_to_json(&yaml).unwrap();
        let value: Value = serde_json::from_str(&json).unwrap();

        assert_eq!(value["yes"], "true");
        assert_eq!(value["number"], "007");
    }

    #[test]
    fn drops_yaml_comments() {
        let json = yaml_to_json("# a comment\nname: Tsuru\n").unwrap();

        assert!(!json.contains("comment"));
        assert!(json.contains("Tsuru"));
    }

    #[test]
    fn converts_empty_yaml_to_null() {
        assert_eq!(yaml_to_json("").unwrap(), "null");
    }

    #[test]
    fn rejects_invalid_yaml() {
        let error = yaml_to_json("name: [unclosed").unwrap_err();

        assert!(error.contains("Invalid YAML"));
    }

    #[test]
    fn rejects_invalid_json() {
        let error = json_to_yaml("{").unwrap_err();

        assert!(error.contains("Invalid JSON"));
    }
}
