//! Small presentation helpers shared by the interface.

use chrono::Utc;

/// Suggested file name for history export dialogs.
pub fn default_export_name() -> String {
    format!(
        "softfern-calc-history-{}.json",
        Utc::now().format("%Y%m%d-%H%M%S")
    )
}

/// Shortens a history expression for display in narrow panels.
pub fn shorten(text: &str, max_chars: usize) -> String {
    let count = text.chars().count();
    if count <= max_chars {
        return text.to_owned();
    }
    let prefix: String = text.chars().take(max_chars.saturating_sub(1)).collect();
    format!("{prefix}…")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shortening_keeps_unicode_safe() {
        assert_eq!(shorten("12345", 3), "12…");
        assert_eq!(shorten("π + 2", 10), "π + 2");
        assert_eq!(shorten("äöü", 2), "ä…");
    }

    #[test]
    fn export_name_is_stable_in_shape() {
        let name = default_export_name();
        assert!(name.starts_with("softfern-calc-history-"));
        assert!(name.ends_with(".json"));
    }
}
