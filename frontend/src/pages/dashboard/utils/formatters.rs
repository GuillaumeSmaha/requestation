//! Formatting utilities for request bodies and data

/// Helper function to detect content type and pretty-print body
/// Returns (formatted_string, format_type)
pub fn format_body(
    body: &str,
    headers: &std::collections::HashMap<String, String>,
) -> (String, &'static str) {
    // Get content-type header (case-insensitive)
    let content_type = headers
        .iter()
        .find(|(k, _)| k.to_lowercase() == "content-type")
        .map(|(_, v)| v.to_lowercase())
        .unwrap_or_default();

    // Try to detect and format based on content type or body structure
    if content_type.contains("json")
        || body.trim_start().starts_with('{')
        || body.trim_start().starts_with('[')
    {
        // Try to parse and pretty-print JSON
        if let Ok(parsed) = serde_json::from_str::<serde_json::Value>(body) {
            if let Ok(pretty) = serde_json::to_string_pretty(&parsed) {
                return (pretty, "json");
            }
        }
        // JSON parsing failed - mark as invalid
        return (body.to_string(), "json_invalid");
    } else if content_type.contains("xml")
        || body.trim_start().starts_with("<?xml")
        || body.trim_start().starts_with('<')
    {
        // Try to format XML
        let (formatted, is_valid) = format_xml_basic(body);
        if is_valid {
            return (formatted, "xml");
        } else {
            return (body.to_string(), "xml_invalid");
        }
    }

    // Return as-is for plain text or unknown formats
    (body.to_string(), "text")
}

/// Format XML using quick-xml library for proper formatting
/// Returns (formatted_string, is_valid)
pub fn format_xml_basic(xml: &str) -> (String, bool) {
    use quick_xml::events::Event;
    use quick_xml::reader::Reader;
    use quick_xml::writer::Writer;

    let mut reader = Reader::from_str(xml);
    reader.config_mut().trim_text(true);

    let mut writer = Writer::new_with_indent(Vec::new(), b' ', 2);

    loop {
        match reader.read_event() {
            Ok(Event::Eof) => break,
            Ok(event) => {
                if writer.write_event(event).is_err() {
                    // If formatting fails, return original as invalid
                    return (xml.to_string(), false);
                }
            }
            Err(_) => {
                // If parsing fails, return original as invalid
                return (xml.to_string(), false);
            }
        }
    }

    match String::from_utf8(writer.into_inner()) {
        Ok(formatted) => (formatted, true),
        Err(_) => (xml.to_string(), false),
    }
}
