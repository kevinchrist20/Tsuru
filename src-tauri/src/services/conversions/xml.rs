use quick_xml::events::{BytesDecl, BytesEnd, BytesRef, BytesStart, BytesText, Event};
use quick_xml::reader::Reader;
use quick_xml::writer::Writer;
use quick_xml::XmlVersion;
use serde_json::{Map, Value};

const DEFAULT_ROOT: &str = "root";
const ARRAY_ITEM: &str = "item";

#[derive(Debug)]
struct XmlNode {
    name: String,
    attributes: Vec<(String, String)>,
    text: String,
    children: Vec<XmlNode>,
}

/// Convert JSON text to XML using the documented `@attribute` / `#text` mapping.
pub fn json_to_xml(input: &str, root: &str) -> Result<String, String> {
    let value: Value =
        serde_json::from_str(input).map_err(|error| format!("Invalid JSON: {error}"))?;
    let root = root.trim();
    let root = if root.is_empty() { DEFAULT_ROOT } else { root };
    validate_name(root).map_err(|error| format!("Invalid root element name: {error}"))?;

    let mut writer = Writer::new_with_indent(Vec::new(), b' ', 2);
    write_event(
        &mut writer,
        Event::Decl(BytesDecl::new("1.0", Some("UTF-8"), None)),
    )?;
    write_element(&mut writer, root, &value)?;

    let mut output = String::from_utf8(writer.into_inner())
        .map_err(|error| format!("Invalid XML output: {error}"))?;
    output.push('\n');

    Ok(output)
}

/// Convert XML text to pretty-printed JSON.
pub fn xml_to_json(input: &str) -> Result<String, String> {
    let value = parse_xml(input)?;

    serde_json::to_string_pretty(&value).map_err(|error| format!("Could not write JSON: {error}"))
}

fn write_event(writer: &mut Writer<Vec<u8>>, event: Event<'_>) -> Result<(), String> {
    writer
        .write_event(event)
        .map_err(|error| format!("Could not write XML: {error}"))
}

fn write_element(writer: &mut Writer<Vec<u8>>, name: &str, value: &Value) -> Result<(), String> {
    match value {
        Value::Object(object) => write_object_element(writer, name, object),
        Value::Array(items) => {
            if items.is_empty() {
                return write_event(writer, Event::Empty(BytesStart::new(name)));
            }

            write_event(writer, Event::Start(BytesStart::new(name)))?;

            for item in items {
                write_element(writer, ARRAY_ITEM, item)?;
            }

            write_event(writer, Event::End(BytesEnd::new(name)))
        }
        _ => {
            let text = scalar_text(value).unwrap_or_default();

            if text.is_empty() {
                write_event(writer, Event::Empty(BytesStart::new(name)))
            } else {
                write_event(writer, Event::Start(BytesStart::new(name)))?;
                write_event(writer, Event::Text(BytesText::new(&text)))?;
                write_event(writer, Event::End(BytesEnd::new(name)))
            }
        }
    }
}

fn write_named_value(
    writer: &mut Writer<Vec<u8>>,
    name: &str,
    value: &Value,
) -> Result<(), String> {
    if let Value::Array(items) = value {
        for item in items {
            write_element(writer, name, item)?;
        }

        return Ok(());
    }

    write_element(writer, name, value)
}

fn write_object_element(
    writer: &mut Writer<Vec<u8>>,
    name: &str,
    object: &Map<String, Value>,
) -> Result<(), String> {
    let mut attributes = Vec::new();
    let mut text = None;
    let mut children = Vec::new();

    for (key, value) in object {
        if let Some(attribute_name) = key.strip_prefix('@') {
            validate_name(attribute_name)
                .map_err(|error| format!("Invalid attribute name `{attribute_name}`: {error}"))?;
            let attribute_value = scalar_text(value).ok_or_else(|| {
                format!("Attribute `{key}` must be a string, number, boolean or null.")
            })?;
            attributes.push((attribute_name.to_string(), attribute_value));
        } else if key == "#text" {
            text =
                Some(scalar_text(value).ok_or_else(|| {
                    "#text must be a string, number, boolean or null.".to_string()
                })?);
        } else {
            validate_name(key).map_err(|error| format!("Invalid element name `{key}`: {error}"))?;
            children.push((key.as_str(), value));
        }
    }

    let has_text = text.as_deref().is_some_and(|value| !value.is_empty());
    let has_attributes = !attributes.is_empty();

    if !has_attributes && !has_text && children.is_empty() {
        return write_event(writer, Event::Empty(BytesStart::new(name)));
    }

    let mut start = BytesStart::new(name);

    for (attribute_name, attribute_value) in &attributes {
        start.push_attribute((attribute_name.as_str(), attribute_value.as_str()));
    }

    if !has_text && children.is_empty() {
        return write_event(writer, Event::Empty(start));
    }

    write_event(writer, Event::Start(start))?;

    if let Some(text) = text.filter(|value| !value.is_empty()) {
        write_event(writer, Event::Text(BytesText::new(&text)))?;
    }

    for (child_name, child_value) in children {
        write_named_value(writer, child_name, child_value)?;
    }

    write_event(writer, Event::End(BytesEnd::new(name)))
}

fn scalar_text(value: &Value) -> Option<String> {
    match value {
        Value::String(value) => Some(value.clone()),
        Value::Number(value) => Some(value.to_string()),
        Value::Bool(value) => Some(value.to_string()),
        Value::Null => Some(String::new()),
        Value::Array(_) | Value::Object(_) => None,
    }
}

fn validate_name(name: &str) -> Result<(), String> {
    let mut characters = name.chars();
    let Some(first) = characters.next() else {
        return Err("names cannot be empty".to_string());
    };

    if !(first.is_alphabetic() || first == '_' || first == ':') {
        return Err(format!("`{name}` must start with a letter, `_` or `:`"));
    }

    if !characters
        .all(|character| character.is_alphanumeric() || matches!(character, '_' | '-' | '.' | ':'))
    {
        return Err(format!(
            "`{name}` contains characters that are not allowed in an XML name"
        ));
    }

    Ok(())
}

fn parse_xml(input: &str) -> Result<Value, String> {
    let mut reader = Reader::from_str(input);
    reader.config_mut().trim_text(false);

    let mut stack: Vec<XmlNode> = Vec::new();
    let mut root: Option<XmlNode> = None;

    loop {
        match reader.read_event() {
            Ok(Event::Start(event)) => {
                stack.push(node_from_start(&event)?);
            }
            Ok(Event::Empty(event)) => {
                let node = node_from_start(&event)?;
                attach_node(node, &mut stack, &mut root)?;
            }
            Ok(Event::End(_)) => {
                let node = stack
                    .pop()
                    .ok_or_else(|| "Invalid XML: unexpected closing tag.".to_string())?;
                attach_node(node, &mut stack, &mut root)?;
            }
            Ok(Event::Text(event)) => {
                let text = event.xml_content(XmlVersion::Implicit1_0);
                push_text(&mut stack, &text, "text")?;
            }
            Ok(Event::CData(event)) => {
                let text = event.xml_content(XmlVersion::Implicit1_0);
                push_text(&mut stack, &text, "CDATA")?;
            }
            Ok(Event::GeneralRef(reference)) => {
                let resolved = resolve_reference(&reference)?;
                push_text(&mut stack, &resolved, "entity reference")?;
            }
            Ok(Event::Eof) => break,
            Ok(Event::Decl(_))
            | Ok(Event::Comment(_))
            | Ok(Event::PI(_))
            | Ok(Event::DocType(_)) => {}
            Err(error) => {
                return Err(format!(
                    "Invalid XML at position {}: {error}",
                    reader.error_position()
                ));
            }
        }
    }

    if !stack.is_empty() {
        return Err("Invalid XML: one or more elements were not closed.".to_string());
    }

    let root = root.ok_or_else(|| "Invalid XML: no root element found.".to_string())?;

    Ok(node_to_json(root))
}

fn node_from_start(event: &BytesStart<'_>) -> Result<XmlNode, String> {
    let name = event.name().as_ref().to_string();
    let mut attributes = Vec::new();

    for attribute in event.attributes() {
        let attribute = attribute.map_err(|error| format!("Invalid XML attribute: {error}"))?;
        let name = attribute.key.as_ref().to_string();
        let value = attribute
            .normalized_value(XmlVersion::Implicit1_0)
            .map_err(|error| format!("Invalid XML attribute value: {error}"))?
            .into_owned();

        attributes.push((name, value));
    }

    Ok(XmlNode {
        name,
        attributes,
        text: String::new(),
        children: Vec::new(),
    })
}

fn attach_node(
    node: XmlNode,
    stack: &mut Vec<XmlNode>,
    root: &mut Option<XmlNode>,
) -> Result<(), String> {
    if let Some(parent) = stack.last_mut() {
        parent.children.push(node);
        return Ok(());
    }

    if root.is_some() {
        return Err("Invalid XML: multiple root elements are not supported.".to_string());
    }

    *root = Some(node);
    Ok(())
}

fn push_text(stack: &mut [XmlNode], text: &str, label: &str) -> Result<(), String> {
    if let Some(current) = stack.last_mut() {
        current.text.push_str(text);
        return Ok(());
    }

    if text.trim().is_empty() {
        return Ok(());
    }

    Err(format!(
        "Invalid XML: {label} found outside the root element."
    ))
}

fn resolve_reference(reference: &BytesRef<'_>) -> Result<String, String> {
    if let Some(character) = reference
        .resolve_char_ref()
        .map_err(|error| format!("Invalid XML character reference: {error}"))?
    {
        return Ok(character.to_string());
    }

    match reference.as_ref() {
        "amp" => Ok("&".to_string()),
        "lt" => Ok("<".to_string()),
        "gt" => Ok(">".to_string()),
        "quot" => Ok("\"".to_string()),
        "apos" => Ok("'".to_string()),
        name => Err(format!("Unsupported XML entity &{name};")),
    }
}

fn node_to_json(node: XmlNode) -> Value {
    let XmlNode {
        attributes,
        text,
        children,
        ..
    } = node;
    let text = text.trim().to_string();

    if attributes.is_empty() && children.is_empty() {
        return Value::String(text);
    }

    let mut object = Map::new();

    for (name, value) in attributes {
        object.insert(format!("@{name}"), Value::String(value));
    }

    if !text.is_empty() {
        object.insert("#text".to_string(), Value::String(text));
    }

    for child in children {
        let child_name = child.name.clone();
        let child_value = node_to_json(child);

        match object.get_mut(&child_name) {
            Some(Value::Array(values)) => values.push(child_value),
            Some(existing) => {
                let previous = std::mem::replace(existing, Value::Null);
                *existing = Value::Array(vec![previous, child_value]);
            }
            None => {
                object.insert(child_name, child_value);
            }
        }
    }

    Value::Object(object)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn round_trip(json: &str) -> Value {
        let xml = json_to_xml(json, "root").unwrap();
        let converted = xml_to_json(&xml).unwrap();
        serde_json::from_str(&converted).unwrap()
    }

    #[test]
    fn converts_json_to_xml_with_attributes_and_text() {
        let json = r##"{"user":{"@id":"7","#text":"Ada","role":"admin"}}"##;
        let xml = json_to_xml(json, "root").unwrap();

        assert!(xml.contains("<?xml version=\"1.0\""));
        assert!(xml.contains("<user id=\"7\">Ada"));
        assert!(xml.contains("<role>admin</role>"));
    }

    #[test]
    fn converts_xml_attributes_and_text_to_json() {
        let xml = r#"<user id="7">Ada</user>"#;
        let json = xml_to_json(xml).unwrap();
        let value: Value = serde_json::from_str(&json).unwrap();

        assert_eq!(value["@id"], "7");
        assert_eq!(value["#text"], "Ada");
    }

    #[test]
    fn converts_text_only_elements_to_strings() {
        let json = xml_to_json("<root><name>Tsuru</name></root>").unwrap();
        let value: Value = serde_json::from_str(&json).unwrap();

        assert_eq!(value["name"], "Tsuru");
    }

    #[test]
    fn converts_repeated_elements_to_arrays() {
        let json = xml_to_json("<root><item>1</item><item>2</item></root>").unwrap();
        let value: Value = serde_json::from_str(&json).unwrap();

        assert_eq!(value["item"], serde_json::json!(["1", "2"]));
    }

    #[test]
    fn round_trips_objects_and_arrays() {
        let input = r#"{"name":"Tsuru","tags":["a","b"],"nested":{"count":2}}"#;
        let value = round_trip(input);

        assert_eq!(value["name"], "Tsuru");
        assert_eq!(value["tags"], serde_json::json!(["a", "b"]));
        assert_eq!(value["nested"]["count"], "2");
    }

    #[test]
    fn round_trips_attributes() {
        let input = r##"{"item":{"@id":"1","#text":"hello"}}"##;
        let value = round_trip(input);

        assert_eq!(value["item"]["@id"], "1");
        assert_eq!(value["item"]["#text"], "hello");
    }

    #[test]
    fn escapes_markup_characters() {
        let xml = json_to_xml(r#"{"value":"<tag> & \"quoted\""}"#, "root").unwrap();

        assert!(xml.contains("&lt;tag&gt;"));
        assert!(xml.contains("&amp;"));
        assert!(xml.contains("quoted"));
    }

    #[test]
    fn decodes_predefined_and_numeric_entities() {
        let json = xml_to_json("<root><value>a &amp; b &#65; &lt;c&gt;</value></root>").unwrap();
        let value: Value = serde_json::from_str(&json).unwrap();

        assert_eq!(value["value"], "a & b A <c>");
    }

    #[test]
    fn wraps_root_arrays_in_item_elements() {
        let xml = json_to_xml("[1,2]", "root").unwrap();

        assert!(xml.contains("<item>1</item>"));
        assert!(xml.contains("<item>2</item>"));
    }

    #[test]
    fn supports_a_custom_root_name() {
        let xml = json_to_xml(r#"{"value":1}"#, "payload").unwrap();

        assert!(xml.contains("<payload>"));
        assert!(!xml.contains("<root>"));
    }

    #[test]
    fn rejects_invalid_json() {
        let error = json_to_xml("{", "root").unwrap_err();

        assert!(error.contains("Invalid JSON"));
    }

    #[test]
    fn rejects_invalid_root_names() {
        let error = json_to_xml("{}", "bad root").unwrap_err();

        assert!(error.contains("Invalid root element name"));
    }

    #[test]
    fn rejects_invalid_xml() {
        let error = xml_to_json("<root><item></root>").unwrap_err();

        assert!(error.contains("Invalid XML"));
    }

    #[test]
    fn rejects_unknown_entities() {
        let error = xml_to_json("<root>&custom;</root>").unwrap_err();

        assert!(error.contains("Unsupported XML entity"));
    }

    #[test]
    fn rejects_objects_as_attribute_values() {
        let error = json_to_xml(r#"{"item":{"@id":{"nested":true}}}"#, "root").unwrap_err();

        assert!(error.contains("must be a string, number, boolean or null"));
    }
}
