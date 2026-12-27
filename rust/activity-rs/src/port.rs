//! The Rust port of `src/utils/activity.py`.
//!
//! Return `Err` where the source throws or raises: the caller gets an error there too.

#![forbid(unsafe_code)]

const OWN_PACKAGES: [&str; 5] = ["utils", "core", "managers", "ui", "ACCELA"];

/// Port of `is_our_logger` (`src/utils/activity.py:45`).
pub fn is_our_logger(name: String) -> Result<bool, String> {
    Ok(OWN_PACKAGES
        .iter()
        .any(|prefix| name == *prefix || name.starts_with(&format!("{prefix}."))))
}
