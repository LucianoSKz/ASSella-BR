//! The Rust port of `src/utils/i18n.py`.
//!
//! Return `Err` where the source throws or raises: the caller gets an error there too.

#![forbid(unsafe_code)]

const DISPLAY_NAMES: &[(&str, &str)] = &[
    ("en", "English"),
    ("pt_BR", "Português (Brasil)"),
    ("pt", "Português"),
    ("es", "Español"),
    ("de", "Deutsch"),
    ("fr", "Français"),
];

/// Port of `language_name` (`src/utils/i18n.py:41`).
pub fn language_name(code: String) -> Result<String, String> {
    Ok(DISPLAY_NAMES
        .iter()
        .find(|(name, _)| *name == code)
        .map_or_else(|| code.clone(), |(_, display)| (*display).to_string()))
}
