//! The Rust port of `src/utils/plugin_games.py` (pure helpers).
//!
//! Return `Err` where the source throws or raises: the caller gets an error there too.

#![forbid(unsafe_code)]

use regex::Regex;
use serde_json::Value;
use std::sync::OnceLock;

fn owner_tag_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    // INFALLIBLE: fixed Unix/Unicode-aware pattern with no user input.
    RE.get_or_init(|| Regex::new(r"\(\s*(\d+)\s*\)").expect("owner tag regex"))
}

fn py_isspace(c: char) -> bool {
    c.is_whitespace() || ('\u{1c}'..='\u{1f}').contains(&c)
}

fn py_strip(text: &str) -> &str {
    text.trim_matches(py_isspace)
}

fn py_str(value: &Value) -> String {
    match value {
        Value::Null => "None".to_string(),
        Value::Bool(true) => "True".to_string(),
        Value::Bool(false) => "False".to_string(),
        Value::Number(n) => n.to_string(),
        Value::String(s) => s.clone(),
        Value::Array(items) => {
            let parts: Vec<String> = items.iter().map(py_repr).collect();
            format!("[{}]", parts.join(", "))
        }
        Value::Object(map) => {
            if map.len() == 1
                && let Some(inner) = map.get("$int").and_then(Value::as_str)
            {
                return inner.to_string();
            }
            let mut parts = Vec::new();
            for (k, v) in map {
                parts.push(format!("'{}': {}", k, py_repr(v)));
            }
            format!("{{{}}}", parts.join(", "))
        }
    }
}

fn py_repr(value: &Value) -> String {
    match value {
        Value::String(s) => format!("'{s}'"),
        other => py_str(other),
    }
}

/// Port of `build_depot_comment` (`src/utils/plugin_games.py:201`).
pub fn build_depot_comment(
    name: String,
    depot_id: String,
    depot_name: String,
    appid: String,
) -> Result<String, String> {
    let _ = depot_id;
    if !depot_name.is_empty() {
        return Ok(format!("{name} - {depot_name} ({appid})"));
    }
    Ok(format!("{name} ({appid})"))
}

/// Port of `build_key_comment` (`src/utils/plugin_games.py:214`).
pub fn build_key_comment(
    name: String,
    depot_id: String,
    depot_name: String,
    appid: String,
) -> Result<String, String> {
    if depot_id == appid {
        return Ok(format!("{name} [AppKey] ({appid})"));
    }
    if !depot_name.is_empty() {
        return Ok(format!("{name} - {depot_name} ({appid})"));
    }
    Ok(format!("{name} ({appid})"))
}

/// Port of `comment_has_owner_tag` (`src/utils/plugin_games.py:229`).
pub fn comment_has_owner_tag(comment: String, appid: Value) -> Result<bool, String> {
    let appid_str = py_strip(&py_str(&appid)).to_string();
    if appid_str.is_empty() || comment.is_empty() {
        return Ok(false);
    }
    Ok(owner_tag_re()
        .captures_iter(&comment)
        .any(|caps| caps.get(1).is_some_and(|g| g.as_str() == appid_str)))
}
