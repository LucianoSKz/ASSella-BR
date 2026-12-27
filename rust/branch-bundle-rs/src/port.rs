//! The Rust port of `src/core/branch_bundle.py`.
//!
//! Return `Err` where the source throws or raises: the caller gets an error there too.

#![forbid(unsafe_code)]

use regex::Regex;
use serde_json::Value;

fn set_manifest_pattern() -> Result<Regex, String> {
    Regex::new(r#"(?i)(setManifestid\([\s\x1c-\x1f]*(\p{Nd}+)[\s\x1c-\x1f]*,[\s\x1c-\x1f]*")([^"]+)(")([\s\x1c-\x1f]*,[\s\x1c-\x1f]*\p{Nd}+[\s\x1c-\x1f]*)?([\s\x1c-\x1f]*\))"#)
        .map_err(|error| error.to_string())
}

// Python `str.splitlines(keepends=True)`.
fn split_lines_keepends(text: &str) -> Vec<String> {
    let chars: Vec<char> = text.chars().collect();
    let mut lines = Vec::new();
    let mut start = 0;
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        let is_break = matches!(
            c,
            '\n' | '\r'
                | '\x0b'
                | '\x0c'
                | '\x1c'
                | '\x1d'
                | '\x1e'
                | '\u{85}'
                | '\u{2028}'
                | '\u{2029}'
        );
        if is_break {
            let end = if c == '\r' && i + 1 < chars.len() && chars[i + 1] == '\n' {
                i + 2
            } else {
                i + 1
            };
            lines.push(chars[start..end].iter().collect());
            i = end;
            start = end;
        } else {
            i += 1;
        }
    }
    if start < chars.len() {
        lines.push(chars[start..].iter().collect());
    }
    lines
}

fn py_truthy(value: &Value) -> bool {
    match value {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|f| f != 0.0),
        Value::String(s) => !s.is_empty(),
        Value::Array(a) => !a.is_empty(),
        Value::Object(o) => !o.is_empty(),
    }
}

fn py_str(value: &Value) -> String {
    match value {
        Value::String(s) => s.clone(),
        Value::Bool(true) => "True".to_string(),
        Value::Bool(false) => "False".to_string(),
        Value::Null => "None".to_string(),
        Value::Number(n) => n.to_string(),
        other => other.to_string(),
    }
}

fn py_type_name(value: &Value) -> &'static str {
    match value {
        Value::Null => "NoneType",
        Value::Bool(_) => "bool",
        Value::Number(n) if n.is_i64() || n.is_u64() => "int",
        Value::Number(_) => "float",
        Value::String(_) => "str",
        Value::Array(_) => "list",
        Value::Object(map) => {
            if map.contains_key("$set") {
                "set"
            } else if map.contains_key("$tuple") {
                "tuple"
            } else {
                "dict"
            }
        }
    }
}

fn contains_dropped(dropped: &Value, depot_id: &str) -> Result<bool, String> {
    match dropped {
        Value::String(s) => Ok(s.contains(depot_id)),
        Value::Array(items) => Ok(items
            .iter()
            .any(|item| matches!(item, Value::String(s) if s == depot_id))),
        Value::Object(map) => {
            if let Some(items) = map.get("$set").and_then(Value::as_array) {
                return Ok(items
                    .iter()
                    .any(|item| matches!(item, Value::String(s) if s == depot_id)));
            }
            if let Some(pairs) = map.get("$dict").and_then(Value::as_array) {
                return Ok(pairs
                    .iter()
                    .filter_map(Value::as_array)
                    .filter(|p| p.len() == 2)
                    .any(|p| matches!(&p[0], Value::String(s) if s == depot_id)));
            }
            Ok(map.contains_key(depot_id))
        }
        other => Err(format!(
            "TypeError: argument of type '{}' is not iterable",
            py_type_name(other)
        )),
    }
}

fn lookup(value: &Value, key: &str) -> Result<Option<Value>, String> {
    match value {
        Value::Object(map) => {
            if let Some(pairs) = map.get("$dict").and_then(Value::as_array) {
                let found = pairs
                    .iter()
                    .filter_map(Value::as_array)
                    .filter(|p| p.len() == 2)
                    .find(|p| matches!(&p[0], Value::String(s) if s == key));
                return Ok(found.map(|p| p[1].clone()));
            }
            Ok(map.get(key).cloned())
        }
        other => Err(format!(
            "AttributeError: '{}' object has no attribute 'get'",
            py_type_name(other)
        )),
    }
}

/// Port of `_rewrite_lua` (`src/core/branch_bundle.py:45`).
pub fn _rewrite_lua(
    lua: String,
    new_gids: Value,
    new_sizes: Value,
    dropped: Value,
) -> Result<String, String> {
    let pattern = set_manifest_pattern()?;
    let mut out = String::new();
    for line in split_lines_keepends(&lua) {
        let Some(m) = pattern.captures(&line) else {
            out.push_str(&line);
            continue;
        };
        let depot_id = m
            .get(2)
            .map(|g| g.as_str())
            .ok_or_else(|| "missing group 2".to_string())?;
        if contains_dropped(&dropped, depot_id)? {
            continue;
        }
        let gid_value = lookup(&new_gids, depot_id)?;
        let gid = match gid_value {
            Some(value) if py_truthy(&value) => py_str(&value),
            _ => {
                out.push_str(&line);
                continue;
            }
        };
        let size_value = lookup(&new_sizes, depot_id)?;
        let size_part = match size_value {
            Some(value) if py_truthy(&value) => format!(", {}", py_str(&value)),
            _ => String::new(),
        };
        let whole = m.get(0).ok_or_else(|| "missing group 0".to_string())?;
        let g1 = m.get(1).map(|g| g.as_str()).unwrap_or("");
        let g4 = m.get(4).map(|g| g.as_str()).unwrap_or("");
        let g6 = m.get(6).map(|g| g.as_str()).unwrap_or("");
        out.push_str(&line[..whole.start()]);
        out.push_str(g1);
        out.push_str(&gid);
        out.push_str(g4);
        out.push_str(&size_part);
        out.push_str(g6);
        out.push_str(&line[whole.end()..]);
    }
    Ok(out)
}
