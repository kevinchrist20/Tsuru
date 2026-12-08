use serde::Serialize;
use serde_json::Value;
use ts_rs::TS;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename_all = "camelCase")]
pub enum JsonDiffKind {
    Added,
    Removed,
    Changed,
}

#[derive(Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename_all = "camelCase")]
pub struct JsonDiffEntry {
    pub path: String,
    pub kind: JsonDiffKind,
    pub before: Option<String>,
    pub after: Option<String>,
}

#[derive(Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename_all = "camelCase")]
pub struct JsonDiffResult {
    pub entries: Vec<JsonDiffEntry>,
    pub added: usize,
    pub removed: usize,
    pub changed: usize,
}

/// Compare two JSON documents structurally, ignoring formatting and object key order.
///
/// When `ignore_array_order` is true, array items are matched as an unordered
/// collection, so reordering alone does not produce a change.
pub fn diff(left: &str, right: &str, ignore_array_order: bool) -> Result<JsonDiffResult, String> {
    let left = parse(left, "Original")?;
    let right = parse(right, "Updated")?;
    let mut entries = Vec::new();

    diff_values(&left, &right, "$", ignore_array_order, &mut entries);

    let added = entries
        .iter()
        .filter(|entry| entry.kind == JsonDiffKind::Added)
        .count();
    let removed = entries
        .iter()
        .filter(|entry| entry.kind == JsonDiffKind::Removed)
        .count();
    let changed = entries
        .iter()
        .filter(|entry| entry.kind == JsonDiffKind::Changed)
        .count();

    Ok(JsonDiffResult {
        entries,
        added,
        removed,
        changed,
    })
}

fn diff_values(
    left: &Value,
    right: &Value,
    path: &str,
    ignore_array_order: bool,
    entries: &mut Vec<JsonDiffEntry>,
) {
    match (left, right) {
        (Value::Object(left_object), Value::Object(right_object)) => {
            for (key, left_value) in left_object {
                let child_path = object_path(path, key);

                match right_object.get(key) {
                    Some(right_value) => diff_values(
                        left_value,
                        right_value,
                        &child_path,
                        ignore_array_order,
                        entries,
                    ),
                    None => entries.push(removed(child_path, left_value)),
                }
            }

            for (key, right_value) in right_object {
                if !left_object.contains_key(key) {
                    entries.push(added(object_path(path, key), right_value));
                }
            }
        }
        (Value::Array(left_items), Value::Array(right_items)) => {
            if ignore_array_order {
                diff_unordered_arrays(left_items, right_items, path, entries);
            } else {
                diff_ordered_arrays(left_items, right_items, path, ignore_array_order, entries);
            }
        }
        _ => {
            if left != right {
                entries.push(changed(path, left, right));
            }
        }
    }
}

fn diff_ordered_arrays(
    left: &[Value],
    right: &[Value],
    path: &str,
    ignore_array_order: bool,
    entries: &mut Vec<JsonDiffEntry>,
) {
    let length = left.len().max(right.len());

    for index in 0..length {
        let child_path = index_path(path, index);

        match (left.get(index), right.get(index)) {
            (Some(left_value), Some(right_value)) => diff_values(
                left_value,
                right_value,
                &child_path,
                ignore_array_order,
                entries,
            ),
            (Some(left_value), None) => entries.push(removed(child_path, left_value)),
            (None, Some(right_value)) => entries.push(added(child_path, right_value)),
            (None, None) => {}
        }
    }
}

fn diff_unordered_arrays(
    left: &[Value],
    right: &[Value],
    path: &str,
    entries: &mut Vec<JsonDiffEntry>,
) {
    let mut matched = vec![false; right.len()];
    let mut unmatched_left = Vec::new();

    for (index, left_value) in left.iter().enumerate() {
        let match_index = right
            .iter()
            .enumerate()
            .find_map(|(right_index, right_value)| {
                (!matched[right_index] && deep_equal(left_value, right_value))
                    .then_some(right_index)
            });

        match match_index {
            Some(right_index) => matched[right_index] = true,
            None => unmatched_left.push((index, left_value)),
        }
    }

    for (index, value) in unmatched_left {
        entries.push(removed(index_path(path, index), value));
    }

    for (index, value) in right.iter().enumerate() {
        if !matched[index] {
            entries.push(added(index_path(path, index), value));
        }
    }
}

/// Deep equality that treats nested arrays as unordered collections.
fn deep_equal(left: &Value, right: &Value) -> bool {
    match (left, right) {
        (Value::Array(left_items), Value::Array(right_items)) => {
            if left_items.len() != right_items.len() {
                return false;
            }

            let mut matched = vec![false; right_items.len()];

            for left_value in left_items {
                let match_index =
                    right_items
                        .iter()
                        .enumerate()
                        .find_map(|(index, right_value)| {
                            (!matched[index] && deep_equal(left_value, right_value))
                                .then_some(index)
                        });

                match match_index {
                    Some(index) => matched[index] = true,
                    None => return false,
                }
            }

            true
        }
        (Value::Object(left_object), Value::Object(right_object)) => {
            left_object.len() == right_object.len()
                && left_object.iter().all(|(key, left_value)| {
                    right_object
                        .get(key)
                        .is_some_and(|right_value| deep_equal(left_value, right_value))
                })
        }
        _ => left == right,
    }
}

fn added(path: String, value: &Value) -> JsonDiffEntry {
    JsonDiffEntry {
        path,
        kind: JsonDiffKind::Added,
        before: None,
        after: Some(render(value)),
    }
}

fn removed(path: String, value: &Value) -> JsonDiffEntry {
    JsonDiffEntry {
        path,
        kind: JsonDiffKind::Removed,
        before: Some(render(value)),
        after: None,
    }
}

fn changed(path: &str, before: &Value, after: &Value) -> JsonDiffEntry {
    JsonDiffEntry {
        path: path.to_string(),
        kind: JsonDiffKind::Changed,
        before: Some(render(before)),
        after: Some(render(after)),
    }
}

fn render(value: &Value) -> String {
    serde_json::to_string_pretty(value).unwrap_or_else(|_| value.to_string())
}

fn object_path(parent: &str, key: &str) -> String {
    if is_identifier(key) {
        format!("{parent}.{key}")
    } else {
        format!("{parent}[{}]", Value::String(key.to_string()))
    }
}

fn index_path(parent: &str, index: usize) -> String {
    format!("{parent}[{index}]")
}

fn is_identifier(key: &str) -> bool {
    let mut characters = key.chars();
    let Some(first) = characters.next() else {
        return false;
    };

    if !(first.is_ascii_alphabetic() || first == '_' || first == '$') {
        return false;
    }

    characters
        .all(|character| character.is_ascii_alphanumeric() || character == '_' || character == '$')
}

fn parse(input: &str, label: &str) -> Result<Value, String> {
    serde_json::from_str(input).map_err(|error| format!("{label} JSON is invalid: {error}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entries(left: &str, right: &str) -> Vec<JsonDiffEntry> {
        diff(left, right, false).unwrap().entries
    }

    #[test]
    fn identical_documents_have_no_changes() {
        let result = diff(
            r#"{"b":2,"a":{"y":true,"x":[1,2]}}"#,
            "{\n  \"a\": { \"x\": [1, 2], \"y\": true },\n  \"b\": 2\n}",
            false,
        )
        .unwrap();

        assert!(result.entries.is_empty());
        assert_eq!((result.added, result.removed, result.changed), (0, 0, 0));
    }

    #[test]
    fn reports_added_and_removed_keys() {
        let entries = entries(r#"{"keep":1,"remove":2}"#, r#"{"keep":1,"add":3}"#);

        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].path, "$.remove");
        assert_eq!(entries[0].kind, JsonDiffKind::Removed);
        assert_eq!(entries[0].before.as_deref(), Some("2"));
        assert!(entries[0].after.is_none());
        assert_eq!(entries[1].path, "$.add");
        assert_eq!(entries[1].kind, JsonDiffKind::Added);
        assert_eq!(entries[1].after.as_deref(), Some("3"));
    }

    #[test]
    fn reports_nested_scalar_changes_with_paths() {
        let entries = entries(
            r#"{"user":{"name":"A","age":30}}"#,
            r#"{"user":{"name":"B","age":30}}"#,
        );

        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].path, "$.user.name");
        assert_eq!(entries[0].kind, JsonDiffKind::Changed);
        assert_eq!(entries[0].before.as_deref(), Some("\"A\""));
        assert_eq!(entries[0].after.as_deref(), Some("\"B\""));
    }

    #[test]
    fn reports_type_changes_as_single_changed_entry() {
        let entries = entries(r#"{"value":1}"#, r#"{"value":{"nested":true}}"#);

        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].path, "$.value");
        assert_eq!(entries[0].kind, JsonDiffKind::Changed);
        assert!(entries[0]
            .after
            .as_deref()
            .unwrap()
            .contains("\"nested\": true"));
    }

    #[test]
    fn compares_arrays_by_index_by_default() {
        let entries = entries(r#"{"items":[1,2,3]}"#, r#"{"items":[1,4,3,5]}"#);

        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].path, "$.items[1]");
        assert_eq!(entries[0].kind, JsonDiffKind::Changed);
        assert_eq!(entries[1].path, "$.items[3]");
        assert_eq!(entries[1].kind, JsonDiffKind::Added);
    }

    #[test]
    fn reports_removed_array_items() {
        let entries = entries("[1,2,3]", "[1]");

        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].path, "$[1]");
        assert_eq!(entries[0].kind, JsonDiffKind::Removed);
        assert_eq!(entries[1].path, "$[2]");
        assert_eq!(entries[1].kind, JsonDiffKind::Removed);
    }

    #[test]
    fn can_ignore_array_order() {
        let result = diff(
            r#"{"tags":["a","b","c"]}"#,
            r#"{"tags":["c","a","b"]}"#,
            true,
        )
        .unwrap();

        assert!(result.entries.is_empty());
    }

    #[test]
    fn ignoring_order_still_reports_value_changes() {
        let result = diff(r#"["a","b"]"#, r#"["b","c"]"#, true).unwrap();

        assert_eq!(result.removed, 1);
        assert_eq!(result.added, 1);
        assert_eq!(result.changed, 0);
        assert_eq!(result.entries[0].path, "$[0]");
        assert_eq!(result.entries[0].kind, JsonDiffKind::Removed);
        assert_eq!(result.entries[1].path, "$[1]");
        assert_eq!(result.entries[1].kind, JsonDiffKind::Added);
    }

    #[test]
    fn unordered_matching_handles_duplicates() {
        let result = diff("[1,1]", "[1]", true).unwrap();

        assert_eq!(result.removed, 1);
        assert_eq!(result.added, 0);
    }

    #[test]
    fn unordered_matching_applies_to_nested_arrays() {
        let result = diff(r#"{"grid":[[1,2],[3]]}"#, r#"{"grid":[[3],[2,1]]}"#, true).unwrap();

        assert!(result.entries.is_empty());
    }

    #[test]
    fn quotes_keys_that_are_not_identifiers() {
        let entries = entries(r#"{"a.b":1}"#, r#"{"a.b":2}"#);

        assert_eq!(entries[0].path, r#"$["a.b"]"#);
    }

    #[test]
    fn result_counts_match_entries() {
        let result = diff(r#"{"a":1,"b":2,"c":3}"#, r#"{"a":9,"c":3,"d":4}"#, false).unwrap();

        assert_eq!(result.removed, 1);
        assert_eq!(result.changed, 1);
        assert_eq!(result.added, 1);
        assert_eq!(result.entries.len(), 3);
    }

    #[test]
    fn reports_root_level_changes() {
        let entries = entries("1", "\"one\"");

        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].path, "$");
        assert_eq!(entries[0].kind, JsonDiffKind::Changed);
    }

    #[test]
    fn rejects_invalid_original_json() {
        let error = diff("{", "{}", false).unwrap_err();

        assert!(error.contains("Original JSON is invalid"));
    }

    #[test]
    fn rejects_invalid_updated_json() {
        let error = diff("{}", "{", false).unwrap_err();

        assert!(error.contains("Updated JSON is invalid"));
    }
}
