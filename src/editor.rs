use std::env;
use std::fs;
use std::io;
use std::process::Command;

/// Result of an external editor session
pub enum EditorResult {
    /// User saved changes with new content
    Saved(String),
    /// User cancelled or content unchanged
    Cancelled,
}

/// Launch the user's preferred editor to edit content.
/// Returns the edited content if changed, or signals cancellation.
pub fn edit_in_external_editor(content: &str) -> io::Result<EditorResult> {
    // Determine file extension based on content
    let extension = if is_json(content) { ".json" } else { ".txt" };

    // Create temp file with appropriate extension
    let temp_file = tempfile::Builder::new()
        .suffix(extension)
        .tempfile()?;

    // Format content for editing (pretty-print JSON)
    let formatted_content = format_for_editing(content);

    // Write content to temp file
    fs::write(temp_file.path(), &formatted_content)?;

    // Get editor from environment
    let editor = env::var("EDITOR")
        .or_else(|_| env::var("VISUAL"))
        .unwrap_or_else(|_| "vim".to_string());

    // Launch editor
    let status = Command::new(&editor)
        .arg(temp_file.path())
        .status()?;

    if !status.success() {
        return Ok(EditorResult::Cancelled);
    }

    // Read back the content
    let edited_content = fs::read_to_string(temp_file.path())?;

    // Normalize the content (compact JSON if it was JSON)
    let normalized = normalize_after_editing(&edited_content, content);

    // Check if content changed
    if normalized == content {
        Ok(EditorResult::Cancelled)
    } else {
        Ok(EditorResult::Saved(normalized))
    }
}

/// Check if a string is valid JSON
pub fn is_json(s: &str) -> bool {
    serde_json::from_str::<serde_json::Value>(s).is_ok()
}

/// Pretty-print JSON, or return as-is if not JSON
pub fn pretty_print_json(s: &str) -> String {
    match serde_json::from_str::<serde_json::Value>(s) {
        Ok(value) => serde_json::to_string_pretty(&value).unwrap_or_else(|_| s.to_string()),
        Err(_) => s.to_string(),
    }
}

/// Format content for editing - pretty-print if JSON
fn format_for_editing(content: &str) -> String {
    pretty_print_json(content)
}

/// Normalize content after editing.
/// If the original was JSON, compact the edited JSON.
/// This preserves the storage format while allowing pretty editing.
fn normalize_after_editing(edited: &str, original: &str) -> String {
    let trimmed = edited.trim();

    // If original was JSON, try to compact the edited content
    if is_json(original) {
        if let Ok(value) = serde_json::from_str::<serde_json::Value>(trimmed) {
            // Compact JSON for storage
            return serde_json::to_string(&value).unwrap_or_else(|_| trimmed.to_string());
        }
    }

    trimmed.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_is_json() {
        assert!(is_json(r#"{"key": "value"}"#));
        assert!(is_json(r#"[1, 2, 3]"#));
        assert!(is_json(r#""hello""#));
        assert!(is_json("123"));
        assert!(is_json("true"));
        assert!(!is_json("not json {"));
        assert!(!is_json("{incomplete"));
    }

    #[test]
    fn test_pretty_print_json() {
        let compact = r#"{"name":"test","value":123}"#;
        let pretty = pretty_print_json(compact);
        assert!(pretty.contains('\n'));
        assert!(pretty.contains("\"name\""));

        // Non-JSON should pass through
        let plain = "just some text";
        assert_eq!(pretty_print_json(plain), plain);
    }

    #[test]
    fn test_normalize_after_editing() {
        let original = r#"{"key":"value"}"#;
        let edited = "{\n  \"key\": \"new_value\"\n}\n";

        let normalized = normalize_after_editing(edited, original);
        assert_eq!(normalized, r#"{"key":"new_value"}"#);

        // Non-JSON should just trim
        let plain_original = "hello";
        let plain_edited = "  world  \n";
        assert_eq!(normalize_after_editing(plain_edited, plain_original), "world");
    }
}
