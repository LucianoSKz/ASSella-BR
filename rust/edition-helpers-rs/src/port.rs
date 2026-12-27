//! The Rust port of `src/utils/edition_helpers.py` (pure helpers).
//!
//! Return `Err` where the source throws or raises: the caller gets an error there too.

#![forbid(unsafe_code)]

use regex::Regex;
use serde_json::{Map, Value};
use std::sync::OnceLock;

fn tag_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    // INFALLIBLE: fixed pattern with no user input.
    RE.get_or_init(|| Regex::new(r"<[^>]+>").expect("tag regex"))
}

fn price_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    // INFALLIBLE: fixed pattern with no user input.
    RE.get_or_init(|| {
        Regex::new(r"\s*-\s*[\$€£¥]\s?\d[\d\.,]*(?:\s+[\$€£¥]?\s?\d[\d\.,]*)*\s*$")
            .expect("price regex")
    })
}

fn py_isspace(c: char) -> bool {
    c.is_whitespace() || ('\u{1c}'..='\u{1f}').contains(&c)
}

fn py_strip(text: &str) -> &str {
    text.trim_matches(py_isspace)
}

fn clean_package(raw_text: &str) -> String {
    if raw_text.is_empty() {
        return String::new();
    }
    let stripped = tag_re().replace_all(raw_text, "").into_owned();
    py_strip(&price_re().replace(&stripped, "")).to_string()
}

/// Port of `clean_package_name` (`src/utils/edition_helpers.py:25`).
pub fn clean_package_name(raw_text: String) -> Result<String, String> {
    Ok(clean_package(&raw_text))
}

fn max_len_int(value: &Value) -> Result<i128, String> {
    match value {
        Value::Null => Ok(30),
        Value::Bool(flag) => Ok(if *flag { 1 } else { 0 }),
        Value::Number(number) => {
            if let Some(i) = number.as_i64() {
                Ok(i as i128)
            } else if let Some(u) = number.as_u64() {
                Ok(u as i128)
            } else if let Some(f) = number.as_f64() {
                Ok(f as i128)
            } else {
                Err("TypeError: max_len must be an int".to_string())
            }
        }
        Value::Object(map) if map.len() == 1 => {
            if let Some(text) = map.get("$int").and_then(Value::as_str) {
                let text = text.trim();
                if let Ok(v) = text.parse::<i128>() {
                    return Ok(v);
                }
                return Ok(if text.starts_with('-') {
                    i128::MIN
                } else {
                    i128::MAX
                });
            }
            Err("TypeError: max_len must be an int".to_string())
        }
        Value::String(text) => text
            .trim()
            .parse::<i128>()
            .map_err(|_| "ValueError: invalid literal for int()".to_string()),
        _ => Err(format!(
            "TypeError: '{}' object cannot be interpreted as an integer",
            py_type_name(value)
        )),
    }
}

/// Port of `make_short_edition_name` (`src/utils/edition_helpers.py:44`).
pub fn make_short_edition_name(
    full_name: String,
    fallback: String,
    max_len: Option<Value>,
) -> Result<String, String> {
    let max_len = match max_len {
        Some(value) => max_len_int(&value)?,
        None => 30,
    };
    let clean = py_strip(&clean_package(&full_name)).to_string();
    if clean.is_empty() {
        return Ok(fallback);
    }
    let lower = clean.to_lowercase();
    let checks: &[(&[&str], &str)] = &[
        (&["complete", "all dlc"], "Complete"),
        (&["deluxe"], "Deluxe"),
        (&["vault"], "Vault"),
        (&["premium"], "Premium"),
        (&["ultimate"], "Ultimate"),
        (&["gold"], "Gold"),
        (&["standard", "base game"], "Standard"),
        (&["goty", "game of the year"], "GOTY"),
        (&["collection"], "Collection"),
        (&["dark arisen"], "Dark Arisen"),
    ];
    for (needles, label) in checks {
        if needles.iter().any(|n| lower.contains(n)) {
            return Ok((*label).to_string());
        }
    }
    let max_len: i128 = max_len;
    let char_len = |s: &str| s.chars().count() as i128;
    if clean.contains(" - ") {
        let sub = py_strip(clean.rsplit(" - ").next().unwrap_or(""));
        let n = char_len(sub);
        if n >= 3 && n <= max_len {
            return Ok(sub.to_string());
        }
    }
    if let Some((_, rest)) = clean.split_once(':') {
        let sub = py_strip(rest);
        let n = char_len(sub);
        if n >= 3 && n <= max_len {
            return Ok(sub.to_string());
        }
    }
    if char_len(&clean) <= max_len {
        return Ok(clean);
    }
    let count = clean.chars().count() as i128;
    // Python `int` is unbounded; slicing with a negative index counts from the end.
    let cut = max_len - 3;
    let end = if cut < 0 {
        (count + cut).max(0)
    } else {
        cut.min(count)
    } as usize;
    let prefix: String = clean.chars().take(end).collect();
    Ok(format!("{}...", py_strip(&prefix)))
}

fn py_type_name(value: &Value) -> &'static str {
    match value {
        Value::Null => "NoneType",
        Value::Bool(_) => "bool",
        Value::Number(_) => "int",
        Value::String(_) => "str",
        Value::Array(_) => "list",
        Value::Object(_) => "dict",
    }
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

fn iterate(value: &Value) -> Result<Vec<Value>, String> {
    match value {
        Value::Array(items) => Ok(items.clone()),
        Value::String(s) => Ok(s.chars().map(|c| Value::String(c.to_string())).collect()),
        Value::Object(map) => Ok(map.keys().map(|k| Value::String(k.clone())).collect()),
        other => Err(format!(
            "TypeError: '{}' object is not iterable",
            py_type_name(other)
        )),
    }
}

fn py_get<'a>(map: &'a Map<String, Value>, key: &str) -> Option<&'a Value> {
    map.get(key)
}

/// Port of `match_selection_to_edition` (`src/utils/edition_helpers.py:655`).
pub fn match_selection_to_edition(
    selected_depots: Value,
    multi_platform_editions: Value,
) -> Result<Option<Value>, String> {
    let mut sel: Vec<String> = Vec::new();
    for item in iterate(&selected_depots)? {
        let text = py_strip(&py_str(&item)).to_string();
        if !text.is_empty() && !sel.contains(&text) {
            sel.push(text);
        }
    }
    let Value::Object(platforms) = multi_platform_editions else {
        return Err(format!(
            "AttributeError: '{}' object has no attribute 'items'",
            py_type_name(&multi_platform_editions)
        ));
    };
    for (_plat, eds) in platforms {
        for ed in iterate(&eds)? {
            let Value::Object(entry) = &ed else {
                return Err(format!(
                    "AttributeError: '{}' object has no attribute 'get'",
                    py_type_name(&ed)
                ));
            };
            let depot_ids = py_get(entry, "depot_ids");
            let mut ed_set: Vec<String> = Vec::new();
            if let Some(ids) = depot_ids {
                for item in iterate(ids)? {
                    let text = py_strip(&py_str(&item)).to_string();
                    if !text.is_empty() && !ed_set.contains(&text) {
                        ed_set.push(text);
                    }
                }
            }
            if sel.len() == ed_set.len() && sel.iter().all(|x| ed_set.contains(x)) {
                return Ok(Some(ed));
            }
        }
    }
    Ok(None)
}
