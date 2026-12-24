//! Shared input bounds for request handlers: page sizes, ID lists and free text.

/// Most IDs one bulk request may name.
pub const MAX_BULK_IDS: usize = 1000;

/// Largest page of `/api/documents`, the same as the MCP document list's.
pub const MAX_DOCUMENT_PAGE: i64 = 100;

/// Largest page of the other list endpoints.
pub const MAX_LIST_PAGE: i64 = 200;

/// Resolves a requested page to `(limit, offset)` that are safe to send to the database:
/// the limit is `default_limit` when absent and is clamped to `1..=max_limit`; the offset is
/// clamped to `0..=i64::MAX - max_limit`, so `offset + limit` never overflows.
pub fn clamp_page(
    limit: Option<i64>,
    offset: Option<i64>,
    default_limit: i64,
    max_limit: i64,
) -> (i64, i64) {
    let limit = limit.unwrap_or(default_limit).clamp(1, max_limit);
    let offset = offset.unwrap_or(0).clamp(0, i64::MAX - max_limit);
    (limit, offset)
}

/// True when `value` has at most `max_chars` characters and no control characters other
/// than newline, carriage return and tab.
pub fn check_text(value: &str, max_chars: usize) -> bool {
    value.chars().count() <= max_chars
        && !value
            .chars()
            .any(|c| c.is_control() && !matches!(c, '\n' | '\r' | '\t'))
}

/// Checks text the user must provide: not blank and at most `max_chars` characters. The error
/// names it `what`.
pub fn check_required(what: &str, text: &str, max_chars: usize) -> Result<(), String> {
    if text.trim().is_empty() {
        return Err(format!("{what} cannot be empty"));
    }
    if text.chars().count() > max_chars {
        return Err(format!(
            "{what} cannot be longer than {max_chars} characters"
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clamp_page_uses_the_default_and_zero_offset_when_absent() {
        assert_eq!(clamp_page(None, None, 25, 100), (25, 0));
    }

    #[test]
    fn clamp_page_raises_negative_values() {
        assert_eq!(clamp_page(Some(-1), Some(-5), 25, 100), (1, 0));
        assert_eq!(clamp_page(Some(0), Some(0), 25, 100).0, 1);
    }

    #[test]
    fn clamp_page_caps_the_limit_and_keeps_the_offset() {
        assert_eq!(clamp_page(Some(i64::MAX), Some(7), 25, 100), (100, 7));
        assert_eq!(clamp_page(Some(100), None, 25, 100), (100, 0));
    }

    #[test]
    fn clamp_page_keeps_offset_plus_limit_from_overflowing() {
        let (limit, offset) = clamp_page(Some(10), Some(i64::MAX), 25, 100);
        assert_eq!(limit, 10);
        assert_eq!(offset, i64::MAX - 100);
        assert!(offset.checked_add(100).is_some());
    }

    #[test]
    fn check_text_allows_newlines_and_tabs_within_the_limit() {
        assert!(check_text("a\nb", 10));
        assert!(check_text("a\tb", 10));
        assert!(check_text("a\r\nb", 10));
        assert!(check_text("", 10));
        assert!(check_text(&"x".repeat(10), 10));
    }

    #[test]
    fn check_text_rejects_other_control_characters() {
        assert!(!check_text("a\u{0}", 10));
        assert!(!check_text("a\u{1b}", 10));
        assert!(!check_text("a\u{7f}", 10));
    }

    #[test]
    fn check_text_counts_characters_not_bytes() {
        assert!(!check_text(&"x".repeat(11), 10));
        assert!(check_text(&"é".repeat(10), 10));
        assert!(!check_text(&"é".repeat(11), 10));
    }
}
