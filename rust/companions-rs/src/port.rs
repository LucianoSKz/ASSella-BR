//! The Rust port of `_version_tuple` (`src/utils/companions.py:243`).
//!
//! Return `Err` where the source throws or raises: the caller gets an error there too.

#![forbid(unsafe_code)]

use regex::Regex;
use serde_json::{Map, Value};

// Python `str.isdecimal()` code points, generated from the running interpreter's Unicode tables.
// Every range starts on a zero digit and holds whole blocks of ten.
const DECIMAL_RANGES: &str = "48-57,1632-1641,1776-1785,1984-1993,2406-2415,2534-2543,2662-2671,2790-2799,2918-2927,3046-3055,3174-3183,3302-3311,3430-3439,3558-3567,3664-3673,3792-3801,3872-3881,4160-4169,4240-4249,6112-6121,6160-6169,6470-6479,6608-6617,6784-6793,6800-6809,6992-7001,7088-7097,7232-7241,7248-7257,42528-42537,43216-43225,43264-43273,43472-43481,43504-43513,43600-43609,44016-44025,65296-65305,66720-66729,68912-68921,69734-69743,69872-69881,69942-69951,70096-70105,70384-70393,70736-70745,70864-70873,71248-71257,71360-71369,71472-71481,71904-71913,72016-72025,72784-72793,73040-73049,73120-73129,73552-73561,92768-92777,92864-92873,93008-93017,120782-120831,123200-123209,123632-123641,124144-124153,125264-125273,130032-130041";

fn decimal_digit(c: char) -> Option<u32> {
    let cp = c as u32;
    DECIMAL_RANGES.split(',').find_map(|part| {
        let (start, end) = match part.split_once('-') {
            Some((a, b)) => (a.parse::<u32>().ok()?, b.parse::<u32>().ok()?),
            None => {
                let v = part.parse::<u32>().ok()?;
                (v, v)
            }
        };
        if !(start..=end).contains(&cp) {
            return None;
        }
        Some((cp - start) % 10)
    })
}

fn digit_run_re() -> Result<Regex, String> {
    Regex::new(r"\p{Nd}+").map_err(|error| error.to_string())
}

// Python `int(text)` for a decimal digit run; folds to an ASCII string for the big-int marker.
fn number_value(run: &str) -> Value {
    let ascii: String = run
        .chars()
        .filter_map(|c| decimal_digit(c).map(|d| char::from(b'0' + d as u8)))
        .collect();
    match ascii.parse::<i64>() {
        Ok(n) => Value::from(n),
        Err(_) => Value::Object(Map::from_iter([("$int".to_string(), Value::String(ascii))])),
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
                if map.contains_key("$undefined") {
                    return false;
                }
                if let Some(inner) = map.get("$int").and_then(Value::as_str) {
                    return inner.chars().any(|c| !matches!(c, '0' | '-' | '+'));
                }
                if let Some(inner) = map.get("$float").and_then(Value::as_str) {
                    return inner.parse::<f64>().is_ok_and(|f| f != 0.0);
                }
                if let Some(inner) = map.get("$num").and_then(Value::as_str) {
                    return inner != "-0";
                }
            }
            !map.is_empty()
        }
    }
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

fn format_dict(map: &Map<String, Value>) -> String {
    format!(
        "{{{}}}",
        map.iter()
            .map(|(k, v)| format!("{}: {}", py_repr_str(k), py_repr(v)))
            .collect::<Vec<_>>()
            .join(", ")
    )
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

/// Port of `_version_tuple` (`src/utils/companions.py:243`).
pub fn _version_tuple(v: Value) -> Result<Value, String> {
    let text = if py_truthy(&v) {
        py_str(&v)
    } else {
        String::new()
    };
    let pattern = digit_run_re()?;
    let items: Vec<Value> = pattern
        .find_iter(&text)
        .take(4)
        .map(|m| number_value(m.as_str()))
        .collect();
    Ok(Value::Object(Map::from_iter([(
        "$tuple".to_string(),
        Value::Array(items),
    )])))
}
