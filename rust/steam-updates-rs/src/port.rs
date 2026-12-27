//! The Rust port of `src/utils/steam_updates.py` (`is_blocking`).
//!
//! Return `Err` where the source throws or raises: the caller gets an error there too.

#![forbid(unsafe_code)]

use std::collections::HashMap;

const TRUE_VALUES: &[&str] = &["enable", "enabled", "true", "1"];
const FALSE_VALUES: &[&str] = &["disable", "disabled", "false", "0"];

fn parse_settings(path: &std::path::Path) -> HashMap<String, String> {
    let mut settings = HashMap::new();
    let Ok(text) = std::fs::read_to_string(path) else {
        return settings;
    };
    // Python `read_text(errors="replace")` never fails on invalid UTF-8.
    for line in text.lines() {
        let line = line.split('#').next().unwrap_or("");
        let line = line.split(';').next().unwrap_or("").trim();
        if line.is_empty() || !line.contains('=') {
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let value = value.trim().trim_matches('"').to_string();
        settings.insert(key.trim().to_lowercase(), value);
    }
    settings
}

/// Port of `is_blocking` (`src/utils/steam_updates.py:122`).
pub fn is_blocking(path: std::path::PathBuf) -> Result<bool, String> {
    let settings = parse_settings(&path);
    let inhibit = settings
        .get("bootstrapperinhibitall")
        .map(|v| v.to_lowercase())
        .unwrap_or_default();
    if TRUE_VALUES.contains(&inhibit.as_str()) {
        return Ok(true);
    }
    let force = settings
        .get("bootstrapperforceselfupdate")
        .map(|v| v.to_lowercase())
        .unwrap_or_default();
    Ok(FALSE_VALUES.contains(&force.as_str()))
}
