//! The Rust port of `src/utils/steam_manifest.py`.
//!
//! Return `Err` where the source throws or raises: the caller gets an error there too.

#![forbid(unsafe_code)]

use serde_json::{Map, Value};

fn py_isspace(c: char) -> bool {
    c.is_whitespace() || ('\u{1c}'..='\u{1f}').contains(&c)
}

fn py_strip(text: &str) -> &str {
    text.trim_matches(py_isspace)
}

fn sanitize_str(text: &str) -> String {
    let clean: String = text
        .chars()
        .filter(|c| !matches!(c, '\\' | '/' | ':' | '*' | '?' | '"' | '<' | '>' | '|'))
        .collect();
    py_strip(&clean).to_string()
}

/// Port of `sanitize_game_name` (`src/utils/steam_manifest.py:15`).
pub fn sanitize_game_name(game_name: String) -> Result<String, String> {
    Ok(sanitize_str(&game_name))
}

fn type_name(value: &Value) -> &str {
    match value {
        Value::Null => "NoneType",
        Value::Bool(_) => "bool",
        Value::Number(number) => {
            if number.is_f64() {
                "float"
            } else {
                "int"
            }
        }
        Value::String(_) => "str",
        Value::Array(_) => "list",
        Value::Object(map) => {
            if map.len() == 2
                && map.get("$object").is_some_and(Value::is_string)
                && map.get("attrs").is_some_and(Value::is_object)
            {
                map.get("$object")
                    .and_then(Value::as_str)
                    .unwrap_or("object")
            } else if map.len() == 1
                && (map.get("$object").is_some_and(Value::is_object)
                    || map.get("$dict").is_some_and(Value::is_array))
            {
                "dict"
            } else if map.len() == 2 && map.contains_key("$repr") && map.contains_key("text") {
                "object"
            } else if map.len() == 1 && map.contains_key("$tuple") {
                "tuple"
            } else if map.len() == 1 && map.contains_key("$set") {
                "set"
            } else if map.len() == 1 && map.contains_key("$bytes") {
                "bytes"
            } else {
                "dict"
            }
        }
    }
}

fn as_dict(value: &Value) -> Option<Vec<(String, Value)>> {
    let Value::Object(map) = value else {
        return None;
    };
    if map.len() == 1
        && let Some(inner) = map.get("$object").and_then(Value::as_object)
    {
        return Some(inner.iter().map(|(k, v)| (k.clone(), v.clone())).collect());
    }
    if map.len() == 1
        && let Some(pairs) = map.get("$dict").and_then(Value::as_array)
    {
        let mut entries = Vec::new();
        for pair in pairs {
            let pair = pair.as_array()?;
            if pair.len() < 2 {
                continue;
            }
            let Value::String(key) = &pair[0] else {
                return None;
            };
            entries.push((key.clone(), pair[1].clone()));
        }
        return Some(entries);
    }
    if map.len() == 2
        && map.get("$object").is_some_and(Value::is_string)
        && map.get("attrs").is_some_and(Value::is_object)
    {
        return None;
    }
    if map.len() == 2 && map.contains_key("$repr") && map.contains_key("text") {
        return None;
    }
    Some(map.iter().map(|(k, v)| (k.clone(), v.clone())).collect())
}

fn dict_get(entries: &[(String, Value)], key: &str, default: Value) -> Value {
    entries
        .iter()
        .find(|(k, _)| k == key)
        .map(|(_, v)| v.clone())
        .unwrap_or(default)
}

fn truthy(value: &Value) -> bool {
    match value {
        Value::Null => false,
        Value::Bool(flag) => *flag,
        Value::Number(number) => number.as_f64().is_some_and(|n| n != 0.0),
        Value::String(text) => !text.is_empty(),
        Value::Array(items) => !items.is_empty(),
        Value::Object(map) => {
            if map.len() == 1
                && let Some(inner) = map.get("$object").and_then(Value::as_object)
            {
                return !inner.is_empty();
            }
            if map.len() == 1
                && let Some(pairs) = map.get("$dict").and_then(Value::as_array)
            {
                return !pairs.is_empty();
            }
            if map.len() == 1 && map.contains_key("$num") {
                return map.get("$num").and_then(Value::as_str) != Some("-0");
            }
            !map.is_empty()
        }
    }
}

fn repr_str(text: &str) -> String {
    let body = text
        .replace('\\', "\\\\")
        .replace('\'', "\\'")
        .replace('\n', "\\n")
        .replace('\r', "\\r")
        .replace('\t', "\\t");
    format!("'{body}'")
}

fn py_str(value: &Value) -> String {
    match value {
        Value::Null => "None".to_string(),
        Value::Bool(true) => "True".to_string(),
        Value::Bool(false) => "False".to_string(),
        Value::Number(number) => number.to_string(),
        Value::String(text) => text.clone(),
        Value::Array(items) => format!(
            "[{}]",
            items.iter().map(py_repr).collect::<Vec<_>>().join(", ")
        ),
        Value::Object(map) => {
            if map.len() == 1 {
                if let Some(text) = map.get("$int").and_then(Value::as_str) {
                    return text.to_string();
                }
                if let Some(text) = map.get("$num").and_then(Value::as_str) {
                    return match text {
                        "NaN" => "nan".to_string(),
                        "Infinity" => "inf".to_string(),
                        "-Infinity" => "-inf".to_string(),
                        "-0" => "-0.0".to_string(),
                        other => other.to_string(),
                    };
                }
                if let Some(text) = map
                    .get("$object")
                    .and_then(Value::as_object)
                    .and_then(|inner| inner.get("$str"))
                    .and_then(Value::as_str)
                {
                    return text.to_string();
                }
            }
            py_repr(value)
        }
    }
}

fn py_repr(value: &Value) -> String {
    match value {
        Value::Null => "None".to_string(),
        Value::Bool(true) => "True".to_string(),
        Value::Bool(false) => "False".to_string(),
        Value::Number(number) => number.to_string(),
        Value::String(text) => repr_str(text),
        Value::Array(items) => format!(
            "[{}]",
            items.iter().map(py_repr).collect::<Vec<_>>().join(", ")
        ),
        Value::Object(map) => {
            if map.len() == 1
                && let Some(text) = map.get("$int").and_then(Value::as_str)
            {
                return text.to_string();
            }
            if map.len() == 1
                && let Some(text) = map.get("$num").and_then(Value::as_str)
            {
                return match text {
                    "NaN" => "nan".to_string(),
                    "Infinity" => "inf".to_string(),
                    "-Infinity" => "-inf".to_string(),
                    "-0" => "-0.0".to_string(),
                    other => other.to_string(),
                };
            }
            if map.len() == 1
                && let Some(pairs) = map.get("$dict").and_then(Value::as_array)
            {
                let parts: Vec<String> = pairs
                    .iter()
                    .filter_map(Value::as_array)
                    .filter(|pair| pair.len() >= 2)
                    .map(|pair| format!("{}: {}", py_repr(&pair[0]), py_repr(&pair[1])))
                    .collect();
                return format!("{{{}}}", parts.join(", "));
            }
            if map.len() == 1
                && let Some(inner) = map.get("$object").and_then(Value::as_object)
            {
                let parts: Vec<String> = inner
                    .iter()
                    .map(|(k, v)| format!("{}: {}", repr_str(k), py_repr(v)))
                    .collect();
                return format!("{{{}}}", parts.join(", "));
            }
            let parts: Vec<String> = map
                .iter()
                .map(|(k, v)| format!("{}: {}", repr_str(k), py_repr(v)))
                .collect();
            format!("{{{}}}", parts.join(", "))
        }
    }
}

/// Port of `get_install_folder_name` (`src/utils/steam_manifest.py:19`).
pub fn get_install_folder_name(game_data: Value) -> Result<Value, String> {
    let Some(entries) = as_dict(&game_data) else {
        return Err(format!(
            "AttributeError: '{}' object has no attribute 'get'",
            type_name(&game_data)
        ));
    };
    let game_name = dict_get(&entries, "game_name", Value::String(String::new()));
    let safe_game_name = if truthy(&game_name) {
        match &game_name {
            Value::String(text) => sanitize_str(text),
            other => {
                return Err(format!(
                    "TypeError: expected string or bytes-like object, got '{}'",
                    type_name(other)
                ));
            }
        }
    } else {
        String::new()
    };
    let raw_install = dict_get(&entries, "installdir", Value::Null);
    let install_folder_name = if truthy(&raw_install) {
        raw_install
    } else {
        Value::String(safe_game_name)
    };
    if truthy(&install_folder_name) {
        return Ok(install_folder_name);
    }
    let appid = dict_get(&entries, "appid", Value::Null);
    Ok(Value::String(format!("App_{}", py_str(&appid))))
}
