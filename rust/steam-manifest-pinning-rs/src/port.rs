//! The Rust port of `normalize_manifest_overrides` (`src/core/native_steam/steam_manifest_pinning.py:73`).
//!
//! Return `Err` where the source throws or raises: the caller gets an error there too.

#![forbid(unsafe_code)]

use serde_json::{Map, Value};

// Python `str.isdigit()` code points, generated from the running interpreter's Unicode tables.
const DIGIT_RANGES: &str = "48-57,178-179,185,1632-1641,1776-1785,1984-1993,2406-2415,2534-2543,2662-2671,2790-2799,2918-2927,3046-3055,3174-3183,3302-3311,3430-3439,3558-3567,3664-3673,3792-3801,3872-3881,4160-4169,4240-4249,4969-4977,6112-6121,6160-6169,6470-6479,6608-6618,6784-6793,6800-6809,6992-7001,7088-7097,7232-7241,7248-7257,8304,8308-8313,8320-8329,9312-9320,9332-9340,9352-9360,9450,9461-9469,9471,10102-10110,10112-10120,10122-10130,42528-42537,43216-43225,43264-43273,43472-43481,43504-43513,43600-43609,44016-44025,65296-65305,66720-66729,68160-68163,68912-68921,69216-69224,69714-69722,69734-69743,69872-69881,69942-69951,70096-70105,70384-70393,70736-70745,70864-70873,71248-71257,71360-71369,71472-71481,71904-71913,72016-72025,72784-72793,73040-73049,73120-73129,73552-73561,92768-92777,92864-92873,93008-93017,120782-120831,123200-123209,123632-123641,124144-124153,125264-125273,127232-127242,130032-130041";

// Start code points of the ten-digit blocks `int()` parses (`str.isdecimal()`), from the
// running interpreter: zero of each block is the start, so the value is the offset.
const DECIMAL_BLOCKS: &[u32] = &[
    48, 1632, 1776, 1984, 2406, 2534, 2662, 2790, 2918, 3046, 3174, 3302, 3430, 3558, 3664, 3792,
    3872, 4160, 4240, 6112, 6160, 6470, 6608, 6784, 6800, 6992, 7088, 7232, 7248, 42528, 43216,
    43264, 43472, 43504, 43600, 44016, 65296, 66720, 68912, 69734, 69872, 69942, 70096, 70384,
    70736, 70864, 71248, 71360, 71472, 71904, 72016, 72784, 73040, 73120, 73552, 92768, 92864,
    93008, 120782, 120792, 120802, 120812, 120822, 123200, 123632, 124144, 125264, 130032,
];

fn py_isdigit(c: char) -> bool {
    let cp = c as u32;
    DIGIT_RANGES
        .split(',')
        .any(|part| match part.split_once('-') {
            Some((a, b)) => {
                let (Ok(a), Ok(b)) = (a.parse::<u32>(), b.parse::<u32>()) else {
                    return false;
                };
                (a..=b).contains(&cp)
            }
            None => part.parse::<u32>() == Ok(cp),
        })
}

fn decimal_value(c: char) -> Option<u32> {
    let cp = c as u32;
    DECIMAL_BLOCKS
        .iter()
        .find(|&&start| (start..start + 10).contains(&cp))
        .map(|&start| cp - start)
}

fn py_isspace(c: char) -> bool {
    c.is_whitespace() || ('\u{1c}'..='\u{1f}').contains(&c)
}

fn py_strip(text: &str) -> &str {
    text.trim_matches(py_isspace)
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
                if let Some(inner) = map.get("$undefined") {
                    let _ = inner;
                    return false;
                }
                if let Some(inner) = map.get("$num").and_then(Value::as_str) {
                    return inner != "-0";
                }
                if let Some(inner) = map.get("$int").and_then(Value::as_str) {
                    return inner.chars().any(|c| !matches!(c, '0' | '-' | '+'));
                }
                if let Some(inner) = map.get("$float").and_then(Value::as_str) {
                    return inner.parse::<f64>().is_ok_and(|f| f != 0.0);
                }
                for key in ["$tuple", "$set"] {
                    if let Some(Value::Array(items)) = map.get(key) {
                        return !items.is_empty();
                    }
                }
                if let Some(Value::Object(inner)) = map.get("$dict") {
                    return !inner.is_empty();
                }
                if let Some(inner) = map.get("$object").and_then(Value::as_object) {
                    return !inner.is_empty();
                }
            }
            !map.is_empty()
        }
    }
}

fn format_dict(map: &Map<String, Value>) -> String {
    format!(
        "{{{}}}",
        map.iter()
            .map(|(k, v)| format!("{}: {}", py_repr_str(k), py_repr(v)))
            .collect::<Vec<_>>()
            .join(", ")
    )
}

fn is_format_char(c: char) -> bool {
    matches!(
        c as u32,
        0x00ad | 0x0600..=0x0605 | 0x061c | 0x06dd | 0x070f | 0x0890..=0x0891 | 0x08e2
            | 0x180e | 0x200b..=0x200f | 0x202a..=0x202e | 0x2060..=0x2064 | 0x2066..=0x206f
            | 0xfeff | 0xfff9..=0xfffb | 0x110bd | 0x110cd | 0x13430..=0x1343f
            | 0x1bca0..=0x1bca3 | 0x1d173..=0x1d17a | 0xe0001 | 0xe0020..=0xe007f
    )
}

// Python `repr()` of a str: quote choice, escapes and `str.isprintable()`.
fn py_repr_str(text: &str) -> String {
    let quote = if text.contains('\'') && !text.contains('"') {
        '"'
    } else {
        '\''
    };
    let mut out = String::with_capacity(text.len() + 2);
    out.push(quote);
    for c in text.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '\t' => out.push_str("\\t"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            c if c == quote => {
                out.push('\\');
                out.push(c);
            }
            c if c != ' ' && (c.is_control() || c.is_whitespace() || is_format_char(c)) => {
                let cp = c as u32;
                if cp < 0x100 {
                    out.push_str(&format!("\\x{cp:02x}"));
                } else if cp < 0x10000 {
                    out.push_str(&format!("\\u{cp:04x}"));
                } else {
                    out.push_str(&format!("\\U{cp:08x}"));
                }
            }
            c => out.push(c),
        }
    }
    out.push(quote);
    out
}

fn py_repr(value: &Value) -> String {
    match value {
        Value::String(text) => py_repr_str(text),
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
                if let Some(inner) = map.get("$num").and_then(Value::as_str) {
                    return match inner {
                        "NaN" => "nan".to_string(),
                        "Infinity" => "inf".to_string(),
                        "-Infinity" => "-inf".to_string(),
                        "-0" => "-0.0".to_string(),
                        other => other.to_string(),
                    };
                }
                if map.contains_key("$undefined") {
                    return "None".to_string();
                }
                if let Some(inner) = map.get("$path") {
                    return match inner {
                        Value::String(text) => text.clone(),
                        other => py_str(other),
                    };
                }
                if let Some(inner) = map.get("$object").and_then(Value::as_object) {
                    return format_dict(inner);
                }
                if let Some(items) = map.get("$tuple").and_then(Value::as_array) {
                    let parts: Vec<String> = items.iter().map(py_repr).collect();
                    return match parts.len() {
                        0 => "()".to_string(),
                        1 => format!("({},)", parts[0]),
                        _ => format!("({})", parts.join(", ")),
                    };
                }
                if let Some(items) = map.get("$set").and_then(Value::as_array) {
                    if items.is_empty() {
                        return "set()".to_string();
                    }
                    return format!(
                        "{{{}}}",
                        items.iter().map(py_repr).collect::<Vec<_>>().join(", ")
                    );
                }
                if let Some(pairs) = map.get("$dict").and_then(Value::as_array) {
                    let parts: Vec<String> = pairs
                        .iter()
                        .filter_map(Value::as_array)
                        .filter(|pair| pair.len() == 2)
                        .map(|pair| format!("{}: {}", py_repr(&pair[0]), py_repr(&pair[1])))
                        .collect();
                    return format!("{{{}}}", parts.join(", "));
                }
                if let Some(items) = map.get("$bytes").and_then(Value::as_array) {
                    let rendered: String = items
                        .iter()
                        .filter_map(Value::as_u64)
                        .map(|byte| byte as u8 as char)
                        .collect();
                    return format!("b'{}'", rendered.replace('\\', "\\\\").replace('\'', "\\'"));
                }
            }
            format_dict(map)
        }
    }
}

// The pairs of a Python dict argument, whichever marker the converter gave it.
fn dict_entries(value: Value) -> Vec<(Value, Value)> {
    match value {
        Value::Object(mut map) => {
            if map.len() == 1
                && let Some(Value::Object(inner)) = map.remove("$object")
            {
                return inner
                    .into_iter()
                    .map(|(k, v)| (Value::String(k), v))
                    .collect();
            }
            if map.len() == 1
                && let Some(Value::Array(pairs)) = map.remove("$dict")
            {
                return pairs
                    .into_iter()
                    .filter_map(|pair| {
                        let mut it = pair.as_array()?.iter().cloned();
                        Some((it.next()?, it.next()?))
                    })
                    .collect();
            }
            map.into_iter()
                .map(|(k, v)| (Value::String(k), v))
                .collect()
        }
        _ => Vec::new(),
    }
}

fn is_dict_like(value: &Value) -> bool {
    match value {
        Value::Object(map) => !map.is_empty() || !is_marker(map),
        _ => false,
    }
}

fn is_marker(map: &Map<String, Value>) -> bool {
    if map.len() == 1 {
        let key = map.keys().next().map(String::as_str).unwrap_or("");
        matches!(
            key,
            "$bytes"
                | "$codepoints"
                | "$complex"
                | "$date"
                | "$datetime"
                | "$decimal"
                | "$dict"
                | "$float"
                | "$fraction"
                | "$int"
                | "$num"
                | "$path"
                | "$range"
                | "$repr"
                | "$set"
                | "$time"
                | "$timedelta"
                | "$tuple"
                | "$undefined"
                | "$utf16"
                | "$uuid"
        )
    } else {
        false
    }
}

fn dict_get<'a>(value: &'a Value, key: &str) -> Option<&'a Value> {
    match value {
        Value::Object(map) => {
            if map.len() == 1
                && let Some(Value::Object(inner)) = map.get("$object")
            {
                return inner.get(key);
            }
            if map.len() == 1 && map.contains_key("$dict") {
                if let Some(Value::Array(pairs)) = map.get("$dict") {
                    for pair in pairs {
                        if let Some(items) = pair.as_array()
                            && items.first() == Some(&Value::String(key.to_string()))
                        {
                            return items.get(1);
                        }
                    }
                }
                return None;
            }
            map.get(key)
        }
        _ => None,
    }
}

// Python `int(text)` where `str.isdigit()` held: decimal digits parse, others raise ValueError.
fn positive_int(text: &str) -> Result<bool, String> {
    if text.is_empty() || !text.chars().all(py_isdigit) {
        return Ok(false);
    }
    let mut positive = false;
    for c in text.chars() {
        let Some(value) = decimal_value(c) else {
            return Err(format!(
                "ValueError: invalid literal for int() with base 10: '{}'",
                text.replace('\'', "\\'")
            ));
        };
        if value != 0 {
            positive = true;
        }
    }
    Ok(positive)
}

/// Port of `normalize_manifest_overrides` (`src/core/native_steam/steam_manifest_pinning.py:73`).
pub fn normalize_manifest_overrides(overrides: Value) -> Result<Value, String> {
    let mut normalized = Map::new();
    if !is_dict_like(&overrides) {
        return Ok(Value::Object(normalized));
    }
    let entries = dict_entries(overrides);
    for (key_value, info) in entries {
        let depot_id = py_strip(&py_str(&key_value)).to_string();
        let gid_value = if is_dict_like(&info) {
            let manifest = dict_get(&info, "manifest_id");
            match manifest {
                Some(v) if py_truthy(v) => v.clone(),
                _ => dict_get(&info, "gid")
                    .cloned()
                    .unwrap_or(Value::String(String::new())),
            }
        } else {
            info
        };
        let gid_str = match &gid_value {
            Value::Null => String::new(),
            value => py_strip(&py_str(value)).to_string(),
        };
        if depot_id.is_empty() || !depot_id.chars().all(py_isdigit) {
            continue;
        }
        if !positive_int(&depot_id)? {
            continue;
        }
        if gid_str.is_empty() || !gid_str.chars().all(py_isdigit) {
            continue;
        }
        if positive_int(&gid_str)? {
            normalized.insert(depot_id, Value::String(gid_str));
        }
    }
    Ok(Value::Object(normalized))
}
