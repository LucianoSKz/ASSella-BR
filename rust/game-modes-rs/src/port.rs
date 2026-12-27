//! The Rust port of `src/utils/game_modes.py`.
//!
//! Replace each `unimplemented!` with the port of the source function. Return `Err` where
//! the source throws or raises: the caller gets an error there too. After changing a
//! signature, run `rust-anything refresh` to regenerate the bindings. `rust-anything diff` checks
//! behavior against what the source recorded.

#![forbid(unsafe_code)]

use serde_json::{Map, Value};

const MARKER_KEYS: &[&str] = &[
    "$bytes",
    "$codepoints",
    "$complex",
    "$cycle",
    "$date",
    "$datetime",
    "$decimal",
    "$dict",
    "$float",
    "$fraction",
    "$int",
    "$num",
    "$numpy",
    "$object",
    "$path",
    "$range",
    "$repr",
    "$set",
    "$time",
    "$timedelta",
    "$tuple",
    "$undefined",
    "$utf16",
    "$uuid",
];

fn is_py_dict(value: &Value) -> bool {
    let Value::Object(map) = value else {
        return false;
    };
    if map.len() == 1 {
        if let Some(inner) = map.get("$object") {
            return inner.is_object();
        }
        if let Some(key) = map.keys().next() {
            if key == "$dict" {
                return true;
            }
            if MARKER_KEYS.contains(&key.as_str()) {
                return false;
            }
        }
    }
    !(map.len() == 2
        && ((map.contains_key("$object") && map.contains_key("attrs"))
            || (map.contains_key("$repr") && map.contains_key("text"))))
}

fn dict_get<'a>(value: &'a Value, key: &str) -> Option<&'a Value> {
    let Value::Object(map) = value else {
        return None;
    };
    if map.len() == 1 {
        if let Some(outer) = map.get("$object")
            && let Some(inner) = outer.as_object()
        {
            return inner.get(key);
        }
        if let Some(Value::Array(pairs)) = map.get("$dict") {
            for pair in pairs {
                if let Value::Array(kv) = pair
                    && kv.len() >= 2
                    && let Value::String(name) = &kv[0]
                    && name == key
                {
                    return Some(&kv[1]);
                }
            }
            return None;
        }
    }
    map.get(key)
}

fn py_truthy(value: &Value) -> bool {
    match value {
        Value::Null => false,
        Value::Bool(flag) => *flag,
        Value::Number(number) => {
            if let Some(i) = number.as_i64() {
                i != 0
            } else if let Some(u) = number.as_u64() {
                u != 0
            } else if let Some(f) = number.as_f64() {
                if f.is_nan() { true } else { f != 0.0 }
            } else {
                true
            }
        }
        Value::String(text) => !text.is_empty(),
        Value::Array(items) => !items.is_empty(),
        Value::Object(map) => {
            if map.len() == 1 {
                if let Some((key, inner)) = map.iter().next() {
                    match key.as_str() {
                        "$int" => {
                            if let Some(text) = inner.as_str() {
                                let digits = text.trim_start_matches(['+', '-']);
                                digits.chars().any(|c| c != '0')
                            } else {
                                true
                            }
                        }
                        "$num" => match inner.as_str() {
                            Some("-0") => false,
                            Some("NaN") | Some("Infinity") | Some("-Infinity") => true,
                            Some(text) => text.parse::<f64>().map(|f| f != 0.0).unwrap_or(true),
                            None => true,
                        },
                        "$object" => match inner {
                            Value::Object(inner_map) => !inner_map.is_empty(),
                            _ => true,
                        },
                        "$bytes" => match inner {
                            Value::Array(items) => !items.is_empty(),
                            Value::String(text) => !text.is_empty(),
                            _ => true,
                        },
                        "$tuple" | "$set" | "$dict" => inner
                            .as_array()
                            .map(|items| !items.is_empty())
                            .unwrap_or(true),
                        "$utf16" | "$codepoints" => inner
                            .as_array()
                            .map(|items| !items.is_empty())
                            .unwrap_or(true),
                        "$path" => match inner {
                            Value::String(text) => !text.is_empty(),
                            _ => true,
                        },
                        _ => true,
                    }
                } else {
                    false
                }
            } else {
                !map.is_empty()
            }
        }
    }
}

fn py_str(value: &Value) -> String {
    match value {
        Value::Null => "None".to_string(),
        Value::Bool(true) => "True".to_string(),
        Value::Bool(false) => "False".to_string(),
        Value::Number(number) => {
            if let Some(i) = number.as_i64() {
                i.to_string()
            } else if let Some(u) = number.as_u64() {
                u.to_string()
            } else if let Some(f) = number.as_f64() {
                if f.is_nan() {
                    "nan".to_string()
                } else if f.is_infinite() {
                    if f > 0.0 { "inf" } else { "-inf" }.to_string()
                } else {
                    format!("{f}")
                }
            } else {
                number.to_string()
            }
        }
        Value::String(text) => text.clone(),
        Value::Array(items) => {
            let parts: Vec<String> = items.iter().map(py_repr).collect();
            format!("[{}]", parts.join(", "))
        }
        Value::Object(map) => {
            if map.len() == 1
                && let Some((key, inner)) = map.iter().next()
            {
                match key.as_str() {
                    "$int" => {
                        if let Some(text) = inner.as_str() {
                            return text.to_string();
                        }
                    }
                    "$num" => {
                        if let Some(text) = inner.as_str() {
                            return match text {
                                "NaN" => "nan".to_string(),
                                "Infinity" => "inf".to_string(),
                                "-Infinity" => "-inf".to_string(),
                                "-0" => "-0.0".to_string(),
                                other => other.to_string(),
                            };
                        }
                    }
                    "$path" => return py_str(inner),
                    "$object" if inner.is_object() => return py_str(inner),
                    _ => {}
                }
            }
            let mut parts: Vec<String> = Vec::with_capacity(map.len());
            if let Some(Value::Array(pairs)) = map.get("$dict") {
                for pair in pairs {
                    if let Value::Array(kv) = pair
                        && kv.len() >= 2
                    {
                        parts.push(format!("{}: {}", py_repr(&kv[0]), py_repr(&kv[1])));
                    }
                }
            } else {
                for (key, item) in map {
                    parts.push(format!(
                        "{}: {}",
                        py_repr(&Value::String(key.clone())),
                        py_repr(item)
                    ));
                }
            }
            format!("{{{}}}", parts.join(", "))
        }
    }
}

fn py_repr(value: &Value) -> String {
    match value {
        Value::String(text) => format!("'{text}'"),
        other => py_str(other),
    }
}

fn source_string(value: Option<&Value>) -> String {
    match value {
        Some(item) if py_truthy(item) => py_str(item),
        _ => String::new(),
    }
}

fn source_in(value: Option<&Value>, choices: &[&str]) -> bool {
    match value {
        Some(Value::String(text)) => choices.contains(&text.as_str()),
        _ => false,
    }
}

/// Port of `is_accela_managed` (`src/utils/game_modes.py:19`).
pub fn is_accela_managed(game: Value) -> Result<bool, String> {
    if !is_py_dict(&game) {
        return Ok(false);
    }
    if !dict_get(&game, "accela_marker_path").is_some_and(py_truthy) {
        let source = source_string(dict_get(&game, "source"));
        let source_owns = matches!(source.as_str(), "at0-m" | "AT0-M" | "plugin_native");
        let flagged = dict_get(&game, "is_atom").is_some_and(py_truthy)
            || dict_get(&game, "is_vapor").is_some_and(py_truthy)
            || dict_get(&game, "is_plugin_game").is_some_and(py_truthy);
        if source_owns || flagged {
            return Ok(false);
        }
    }
    let managed = dict_get(&game, "accela_marker_path").is_some_and(py_truthy)
        || source_in(dict_get(&game, "source"), &["ACCELA", "Standalone"])
        || dict_get(&game, "is_accela_install").is_some_and(py_truthy)
        || dict_get(&game, "is_standalone").is_some_and(py_truthy);
    Ok(managed)
}

/// Port of `is_atom_managed` (`src/utils/game_modes.py:145`).
pub fn is_atom_managed(game: Value) -> Result<bool, String> {
    if !is_py_dict(&game) {
        return Ok(false);
    }
    if is_accela_managed(game.clone())? {
        return Ok(false);
    }
    let flagged = dict_get(&game, "is_atom").is_some_and(py_truthy)
        || dict_get(&game, "is_vapor").is_some_and(py_truthy)
        || dict_get(&game, "is_plugin_game").is_some_and(py_truthy)
        || source_in(dict_get(&game, "source"), &["at0-m"]);
    Ok(flagged)
}
