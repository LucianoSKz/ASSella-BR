//! The Rust port of `src/ui/dialogs/depot_selection/depot_metadata.py`.
//!
//! Return `Err` where the source throws or raises: the caller gets an error there too.

#![forbid(unsafe_code)]

use regex::Regex;
use serde_json::{Map, Value};
use std::sync::OnceLock;

fn py_isspace(c: char) -> bool {
    c.is_whitespace() || ('\u{1c}'..='\u{1f}').contains(&c)
}

fn py_strip(text: &str) -> &str {
    text.trim_matches(py_isspace)
}

fn marker_type_name(map: &Map<String, Value>) -> Option<&str> {
    if map.len() == 2
        && ((map.contains_key("$object") && map.contains_key("attrs"))
            || (map.contains_key("$repr") && map.contains_key("text")))
    {
        return Some("object");
    }
    if map.len() != 1 {
        return None;
    }
    let (key, inner) = map.iter().next()?;
    Some(match key.as_str() {
        "$int" => "int",
        "$num" | "$float" => "float",
        "$undefined" => "NoneType",
        "$tuple" => "tuple",
        "$set" => "set",
        "$bytes" => "bytes",
        "$path" => "PosixPath",
        "$utf16" | "$codepoints" => "str",
        "$cycle" | "$range" => "list",
        "$object" if inner.is_object() => "dict",
        "$dict" => "dict",
        "$repr" | "$date" | "$datetime" | "$time" | "$timedelta" | "$decimal" | "$fraction"
        | "$complex" | "$uuid" => "object",
        _ => return None,
    })
}

fn py_type_name(value: &Value) -> &str {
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
                return map
                    .get("$object")
                    .and_then(Value::as_str)
                    .unwrap_or("object");
            }
            marker_type_name(map).unwrap_or("dict")
        }
    }
}

fn py_truthy(value: &Value) -> bool {
    match value {
        Value::Null => false,
        Value::Bool(flag) => *flag,
        Value::Number(number) => number.as_f64().is_some_and(|f| f != 0.0),
        Value::String(text) => !text.is_empty(),
        Value::Array(items) => !items.is_empty(),
        Value::Object(map) => {
            if map.len() == 1 {
                if let Some(inner) = map.get("$object").and_then(Value::as_object) {
                    return !inner.is_empty();
                }
                if let Some(pairs) = map.get("$dict").and_then(Value::as_array) {
                    return !pairs.is_empty();
                }
                match map.iter().next() {
                    Some((key, _)) if key == "$undefined" => return false,
                    Some((key, _)) if key == "$num" => {
                        return map.get("$num").and_then(Value::as_str) != Some("-0");
                    }
                    Some((key, inner)) if key == "$int" => {
                        return inner
                            .as_str()
                            .is_some_and(|d| d.chars().any(|c| !matches!(c, '0' | '-' | '+')));
                    }
                    Some((key, inner))
                        if matches!(
                            key.as_str(),
                            "$tuple" | "$set" | "$bytes" | "$utf16" | "$codepoints"
                        ) =>
                    {
                        return inner.as_array().is_some_and(|items| !items.is_empty());
                    }
                    _ => {}
                }
            }
            !map.is_empty()
        }
    }
}

fn is_py_dict(value: &Value) -> bool {
    match value {
        Value::Object(map) => match marker_type_name(map) {
            Some(kind) => kind == "dict",
            None => true,
        },
        _ => false,
    }
}

fn dict_get<'a>(value: &'a Value, key: &str) -> Result<Option<&'a Value>, String> {
    let Value::Object(map) = value else {
        return Err(format!(
            "AttributeError: '{}' object has no attribute 'get'",
            py_type_name(value)
        ));
    };
    if map.len() == 1 {
        if let Some(inner) = map.get("$object").and_then(Value::as_object) {
            return Ok(inner.get(key));
        }
        if let Some(pairs) = map.get("$dict").and_then(Value::as_array) {
            return Ok(pairs
                .iter()
                .filter_map(Value::as_array)
                .find(|kv| kv.len() >= 2 && kv[0].as_str() == Some(key))
                .and_then(|kv| kv.get(1)));
        }
    }
    if let Some(kind) = marker_type_name(map)
        && kind != "dict"
    {
        return Err(format!(
            "AttributeError: '{kind}' object has no attribute 'get'"
        ));
    }
    Ok(map.get(key))
}

fn dict_items(value: &Value) -> Result<Vec<(Value, Value)>, String> {
    let Value::Object(map) = value else {
        return Err(format!(
            "AttributeError: '{}' object has no attribute 'items'",
            py_type_name(value)
        ));
    };
    if map.len() == 1 {
        if let Some(inner) = map.get("$object").and_then(Value::as_object) {
            return Ok(inner
                .iter()
                .map(|(k, v)| (Value::String(k.clone()), v.clone()))
                .collect());
        }
        if let Some(pairs) = map.get("$dict").and_then(Value::as_array) {
            return Ok(pairs
                .iter()
                .filter_map(Value::as_array)
                .filter(|kv| kv.len() >= 2)
                .map(|kv| (kv[0].clone(), kv[1].clone()))
                .collect());
        }
    }
    if let Some(kind) = marker_type_name(map)
        && kind != "dict"
    {
        return Err(format!(
            "AttributeError: '{kind}' object has no attribute 'items'"
        ));
    }
    Ok(map
        .iter()
        .map(|(k, v)| (Value::String(k.clone()), v.clone()))
        .collect())
}

fn py_repr(value: &Value) -> String {
    match value {
        Value::String(text) => format!("'{}'", text.replace('\\', "\\\\").replace('\'', "\\'")),
        other => py_str(other),
    }
}

fn py_str(value: &Value) -> String {
    match value {
        Value::Null => "None".to_string(),
        Value::Bool(flag) => (if *flag { "True" } else { "False" }).to_string(),
        Value::Number(number) => number.to_string(),
        Value::String(text) => text.clone(),
        Value::Array(items) => format!(
            "[{}]",
            items.iter().map(py_repr).collect::<Vec<_>>().join(", ")
        ),
        Value::Object(map) => {
            if map.len() == 1 {
                if let Some(inner) = map.get("$int").and_then(Value::as_str) {
                    return inner.to_string();
                }
                if let Some(inner) = map.get("$float").and_then(Value::as_str) {
                    return inner.to_string();
                }
                if map.contains_key("$undefined") {
                    return "None".to_string();
                }
                if let Some(items) = map.get("$tuple").and_then(Value::as_array) {
                    let parts: Vec<String> = items.iter().map(py_repr).collect();
                    return match parts.len() {
                        0 => "()".to_string(),
                        1 => format!("({},)", parts[0]),
                        _ => format!("({})", parts.join(", ")),
                    };
                }
            }
            format!(
                "{{{}}}",
                map.iter()
                    .map(|(k, v)| format!("'{}': {}", k, py_repr(v)))
                    .collect::<Vec<_>>()
                    .join(", ")
            )
        }
    }
}

fn placeholder_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        // INFALLIBLE: fixed pattern with no user input.
        Regex::new(r"(?i)^(?:\[.*?\]\s*)?(?:Depot|DLC)\s+\d+$").expect("fixed regex")
    })
}

fn placeholder_match(text: &str) -> bool {
    placeholder_re().is_match(py_strip(text))
}

/// Port of `is_placeholder_desc` (`src/ui/dialogs/depot_selection/depot_metadata.py:32`).
pub fn is_placeholder_desc(desc: Value) -> Result<bool, String> {
    let text = if py_truthy(&desc) {
        py_str(&desc)
    } else {
        String::new()
    };
    Ok(placeholder_match(&text))
}

/// Port of `needs_name` (`src/ui/dialogs/depot_selection/depot_metadata.py:37`).
pub fn needs_name(depot: Value) -> Result<bool, String> {
    if !is_py_dict(&depot) {
        return Ok(false);
    }
    let desc = match dict_get(&depot, "desc")? {
        Some(found) if py_truthy(found) => py_str(found),
        _ => String::new(),
    };
    let desc = py_strip(&desc);
    Ok(desc.is_empty() || placeholder_match(desc))
}

/// Port of `needs_size` (`src/ui/dialogs/depot_selection/depot_metadata.py:45`).
pub fn needs_size(depot: Value) -> Result<bool, String> {
    if !is_py_dict(&depot) {
        return Ok(false);
    }
    let size = dict_get(&depot, "size")?.is_some_and(py_truthy);
    let size_str = dict_get(&depot, "size_str")?.is_some_and(py_truthy);
    Ok(!size && !size_str)
}

const DECIMAL_RANGES: &str = "48-57,1632-1641,1776-1785,1984-1993,2406-2415,2534-2543,2662-2671,2790-2799,2918-2927,3046-3055,3174-3183,3302-3311,3430-3439,3558-3567,3664-3673,3792-3801,3872-3881,4160-4169,4240-4249,6112-6121,6160-6169,6470-6479,6608-6617,6784-6793,6800-6809,6992-7001,7088-7097,7232-7241,7248-7257,42528-42537,43216-43225,43264-43273,43472-43481,43504-43513,43600-43609,44016-44025,65296-65305,66720-66729,68912-68921,68928-68937,69734-69743,69872-69881,69942-69951,70096-70105,70384-70393,70736-70745,70864-70873,71248-71257,71360-71369,71376-71395,71472-71481,71904-71913,72016-72025,72688-72697,72784-72793,73040-73049,73120-73129,73552-73561,90416-90425,92768-92777,92864-92873,93008-93017,93552-93561,118000-118009,120782-120831,123200-123209,123632-123641,124144-124153,124401-124410,125264-125273,130032-130041";

fn decimal_digit(c: char) -> Option<u8> {
    for part in DECIMAL_RANGES.split(',') {
        if let Some((a, b)) = part.split_once('-') {
            let a: u32 = a.parse().ok()?;
            let b: u32 = b.parse().ok()?;
            let cp = c as u32;
            if (a..=b).contains(&cp) {
                return Some((cp - a) as u8);
            }
        }
    }
    None
}

fn canonical_int(negative: bool, digits: &str) -> Option<Value> {
    let trimmed = digits.trim_start_matches('0');
    if trimmed.is_empty() {
        return None;
    }
    let text = if negative {
        format!("-{trimmed}")
    } else {
        trimmed.to_string()
    };
    match text.parse::<i64>() {
        Ok(small) => Some(Value::Number(small.into())),
        Err(_) => Some(Value::Object(Map::from_iter([(
            "$int".to_string(),
            Value::String(text),
        )]))),
    }
}

fn int_from_float(value: f64) -> Result<Option<Value>, String> {
    if value.is_nan() {
        return Ok(None);
    }
    if value.is_infinite() {
        return Err("OverflowError: cannot convert float infinity to integer".to_string());
    }
    let text = format!("{:.0}", value.trunc());
    match text.strip_prefix('-') {
        Some(rest) => Ok(canonical_int(true, rest)),
        None => Ok(canonical_int(false, &text)),
    }
}

fn parse_int_text(text: &str) -> Option<Value> {
    let trimmed = py_strip(text);
    let (negative, body) = match trimmed.strip_prefix('-') {
        Some(rest) => (true, rest),
        None => (false, trimmed.strip_prefix('+').unwrap_or(trimmed)),
    };
    if body.is_empty() || body.starts_with('_') || body.ends_with('_') || body.contains("__") {
        return None;
    }
    let mut digits = String::new();
    for c in body.chars() {
        if c == '_' {
            continue;
        }
        digits.push(char::from(b'0' + decimal_digit(c)?));
    }
    if digits.is_empty() {
        return None;
    }
    canonical_int(negative, &digits)
}

/// `_as_int`: 0 on TypeError/ValueError, and OverflowError for infinity.
fn as_int(value: Option<&Value>) -> Result<Option<Value>, String> {
    let Some(value) = value else {
        return Ok(None);
    };
    match value {
        Value::Bool(flag) => Ok(flag.then(|| Value::Number(1.into()))),
        Value::Number(number) => {
            if let Some(v) = number.as_i64() {
                return Ok((v != 0).then(|| Value::Number(v.into())));
            }
            if let Some(v) = number.as_u64() {
                return Ok((v != 0).then(|| Value::Number(v.into())));
            }
            int_from_float(number.as_f64().unwrap_or(f64::NAN))
        }
        Value::String(text) => Ok(parse_int_text(text)),
        Value::Object(map) => {
            if let Some(digits) = map.get("$int").and_then(Value::as_str) {
                Ok(parse_int_text(digits))
            } else if let Some(digits) = map.get("$float").and_then(Value::as_str) {
                int_from_float(digits.parse::<f64>().unwrap_or(f64::NAN))
            } else if let Some(label) = map.get("$num").and_then(Value::as_str) {
                match label {
                    "Infinity" => int_from_float(f64::INFINITY),
                    "-Infinity" => int_from_float(f64::NEG_INFINITY),
                    _ => Ok(None),
                }
            } else if let Some(bytes) = map.get("$bytes").and_then(Value::as_array) {
                let bytes: Vec<u8> = bytes
                    .iter()
                    .filter_map(Value::as_u64)
                    .map(|b| b as u8)
                    .collect();
                match std::str::from_utf8(&bytes) {
                    Ok(text) => Ok(parse_int_text(text)),
                    Err(_) => Ok(None),
                }
            } else {
                Ok(None)
            }
        }
        _ => Ok(None),
    }
}

fn size_or_download(entry: &Value) -> Result<Option<&Value>, String> {
    match dict_get(entry, "size")? {
        Some(found) if py_truthy(found) => Ok(Some(found)),
        _ => dict_get(entry, "download"),
    }
}

/// Port of `manifest_size` (`src/ui/dialogs/depot_selection/depot_metadata.py:59`).
///
/// `branch` defaults to `""` in the source.
pub fn manifest_size(depot: Value, branch: String) -> Result<Value, String> {
    let zero = Value::Number(0.into());
    if !is_py_dict(&depot) {
        return Ok(zero);
    }
    if let Some(size) = as_int(dict_get(&depot, "size")?)? {
        return Ok(size);
    }
    let Some(manifests) = dict_get(&depot, "manifests")? else {
        return Ok(zero);
    };
    if !is_py_dict(manifests) {
        return Ok(zero);
    }
    let entry = match dict_get(manifests, &branch)? {
        Some(found) if py_truthy(found) => Some(found),
        _ => dict_get(manifests, "public")?,
    };
    if let Some(entry) = entry
        && is_py_dict(entry)
        && let Some(size) = as_int(size_or_download(entry)?)?
    {
        return Ok(size);
    }
    for (_, value) in dict_items(manifests)? {
        if is_py_dict(&value)
            && let Some(size) = as_int(size_or_download(&value)?)?
        {
            return Ok(size);
        }
    }
    Ok(zero)
}
