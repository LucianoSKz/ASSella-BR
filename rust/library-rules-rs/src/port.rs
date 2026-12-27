//! The Rust port of `src/utils/library_rules.py`.
//!
//! Replace each `unimplemented!` with the port of the source function. Return `Err` where
//! the source throws or raises: the caller gets an error there too. After changing a
//! signature, run `rust-anything refresh` to regenerate the bindings. `rust-anything diff` checks
//! behavior against what the source recorded.

#![forbid(unsafe_code)]

use regex::Regex;
use serde_json::Value;
use std::sync::OnceLock;

fn placeholder_name_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        // INFALLIBLE: fixed literal pattern.
        Regex::new(
            r"(?i)\A(?:app(?:id)?[\s\x{1c}-\x{1f}_:\-]*\d+|unknown(?:[\s\x{1c}-\x{1f}]+app)?[\s\x{1c}-\x{1f}_:\-]*\d*)\z",
        )
        .expect("placeholder name regex compiles")
    })
}

fn demo_suffix_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        // INFALLIBLE: fixed literal pattern.
        Regex::new(r"(?i)(?:\A|[\s\x{1c}-\x{1f}_\-\(\[])demo[)\]]*\z")
            .expect("demo suffix regex compiles")
    })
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
            if map.len() == 1
                && let Some((key, inner)) = map.iter().next()
            {
                return match key.as_str() {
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
                    "$bytes" | "$tuple" | "$set" | "$dict" | "$utf16" | "$codepoints" => inner
                        .as_array()
                        .map(|items| !items.is_empty())
                        .unwrap_or(true),
                    "$path" => true,
                    _ => true,
                };
            }
            !map.is_empty()
        }
    }
}

fn py_float_repr(value: f64) -> String {
    if value.is_nan() {
        return "nan".to_string();
    }
    if value.is_infinite() {
        return if value > 0.0 { "inf" } else { "-inf" }.to_string();
    }
    if value == 0.0 {
        return if value.is_sign_negative() {
            "-0.0"
        } else {
            "0.0"
        }
        .to_string();
    }
    let sign = if value < 0.0 { "-" } else { "" };
    let magnitude = value.abs();
    let sci = format!("{magnitude:e}");
    let Some((mantissa, exponent)) = sci.split_once('e') else {
        return format!("{value:?}");
    };
    let exponent: i32 = exponent.parse().unwrap_or(0);
    let digits: String = mantissa.chars().filter(|c| *c != '.').collect();
    let digits = digits.trim_end_matches('0');
    let digits = if digits.is_empty() { "0" } else { digits };
    let len = digits.len() as i32;
    if (-4..16).contains(&exponent) {
        if exponent >= 0 {
            let int_len = exponent + 1;
            if len <= int_len {
                let mut out = digits.to_string();
                out.push_str(&"0".repeat((int_len - len) as usize));
                out.push_str(".0");
                return format!("{sign}{out}");
            }
            let (whole, frac) = digits.split_at(int_len as usize);
            return format!("{sign}{whole}.{frac}");
        }
        let zeros = (-exponent - 1) as usize;
        return format!("{sign}0.{}{digits}", "0".repeat(zeros));
    }
    let head = &digits[..1];
    let tail = &digits[1..];
    let exp_sign = if exponent >= 0 { '+' } else { '-' };
    let exp_abs = exponent.abs();
    if tail.is_empty() {
        format!("{sign}{head}e{exp_sign}{exp_abs:02}")
    } else {
        format!("{sign}{head}.{tail}e{exp_sign}{exp_abs:02}")
    }
}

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
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if c == quote => {
                out.push('\\');
                out.push(c);
            }
            c if (c as u32) < 0x20 || (0x7f..=0x9f).contains(&(c as u32)) => {
                out.push_str(&format!("\\x{:02x}", c as u32));
            }
            c => out.push(c),
        }
    }
    out.push(quote);
    out
}

fn py_repr_bytes(bytes: &[u8]) -> String {
    let has_single = bytes.contains(&b'\'');
    let has_double = bytes.contains(&b'"');
    let quote = if has_single && !has_double {
        b'"'
    } else {
        b'\''
    };
    let mut out = String::from("b");
    out.push(quote as char);
    for &byte in bytes {
        match byte {
            b'\\' => out.push_str("\\\\"),
            b'\n' => out.push_str("\\n"),
            b'\r' => out.push_str("\\r"),
            b'\t' => out.push_str("\\t"),
            b if b == quote => {
                out.push('\\');
                out.push(b as char);
            }
            0x20..=0x7e => out.push(byte as char),
            b => out.push_str(&format!("\\x{b:02x}")),
        }
    }
    out.push(quote as char);
    out
}

fn value_bytes(value: &Value) -> Option<Vec<u8>> {
    let Value::Array(items) = value else {
        return None;
    };
    Some(
        items
            .iter()
            .filter_map(|item| item.as_u64().map(|b| b as u8))
            .collect(),
    )
}

fn decode_utf16_items(items: &[Value]) -> String {
    let units: Vec<u16> = items
        .iter()
        .filter_map(|item| item.as_u64().map(|u| u as u16))
        .collect();
    String::from_utf16_lossy(&units)
}

fn decode_codepoints(items: &[Value]) -> String {
    items
        .iter()
        .filter_map(|item| item.as_u64().and_then(|u| u32::try_from(u).ok()))
        .filter_map(char::from_u32)
        .collect()
}

fn py_str(value: &Value) -> String {
    match value {
        Value::Null => "None".to_string(),
        Value::Bool(true) => "True".to_string(),
        Value::Bool(false) => "False".to_string(),
        Value::Number(number) => {
            if let Some(i) = number.as_i64() {
                if number.is_f64() {
                    py_float_repr(number.as_f64().unwrap_or(f64::NAN))
                } else {
                    i.to_string()
                }
            } else if let Some(u) = number.as_u64() {
                u.to_string()
            } else if let Some(f) = number.as_f64() {
                py_float_repr(f)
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
                    "$float" => {
                        if let Some(text) = inner.as_str()
                            && let Ok(f) = text.parse::<f64>()
                        {
                            return py_float_repr(f);
                        }
                    }
                    "$path" => {
                        if let Some(text) = inner.as_str() {
                            return text.to_string();
                        }
                        if let Some(bytes) = value_bytes(inner) {
                            return String::from_utf8_lossy(&bytes).into_owned();
                        }
                    }
                    "$bytes" => {
                        if let Some(bytes) = value_bytes(inner) {
                            return py_repr_bytes(&bytes);
                        }
                    }
                    "$tuple" => {
                        if let Some(items) = inner.as_array() {
                            let parts: Vec<String> = items.iter().map(py_repr).collect();
                            if parts.len() == 1 {
                                return format!("({},)", parts[0]);
                            }
                            return format!("({})", parts.join(", "));
                        }
                    }
                    "$set" => {
                        if let Some(items) = inner.as_array() {
                            let parts: Vec<String> = items.iter().map(py_repr).collect();
                            if parts.is_empty() {
                                return "set()".to_string();
                            }
                            return format!("{{{}}}", parts.join(", "));
                        }
                    }
                    "$utf16" => {
                        if let Some(items) = inner.as_array() {
                            return decode_utf16_items(items);
                        }
                    }
                    "$codepoints" => {
                        if let Some(items) = inner.as_array() {
                            return decode_codepoints(items);
                        }
                    }
                    "$object" if inner.is_object() => return py_str(inner),
                    "$dict" => {
                        if let Some(items) = inner.as_array() {
                            let mut parts: Vec<String> = Vec::new();
                            for pair in items {
                                if let Value::Array(kv) = pair
                                    && kv.len() >= 2
                                {
                                    parts.push(format!("{}: {}", py_repr(&kv[0]), py_repr(&kv[1])));
                                }
                            }
                            return format!("{{{}}}", parts.join(", "));
                        }
                    }
                    "$object" => {
                        if let Some(name) = inner.as_str() {
                            let attrs = map.get("attrs");
                            if let Some(Value::Object(attrs_map)) = attrs {
                                let parts: Vec<String> = attrs_map
                                    .iter()
                                    .map(|(k, v)| format!("{k}={}", py_repr(v)))
                                    .collect();
                                return format!("{name}({})", parts.join(", "));
                            }
                            return format!("<{name} object>");
                        }
                    }
                    _ => {}
                }
            }
            let mut parts: Vec<String> = Vec::new();
            for (key, item) in map {
                parts.push(format!(
                    "{}: {}",
                    py_repr(&Value::String(key.clone())),
                    py_repr(item)
                ));
            }
            format!("{{{}}}", parts.join(", "))
        }
    }
}

fn py_repr(value: &Value) -> String {
    match value {
        Value::String(text) => py_repr_str(text),
        Value::Object(map) if map.len() == 1 => {
            if let Some(Value::Array(items)) = map.get("$bytes") {
                let bytes: Vec<u8> = items
                    .iter()
                    .filter_map(|item| item.as_u64().map(|b| b as u8))
                    .collect();
                return py_repr_bytes(&bytes);
            }
            py_str(value)
        }
        other => py_str(other),
    }
}

/// Port of `is_placeholder_game_name` (`src/utils/library_rules.py:30`).
///
/// `appid` defaults to `None` in the source.
pub fn is_placeholder_game_name(name: Value, appid: Option<Value>) -> Result<bool, String> {
    if name.is_null() {
        return Ok(true);
    }
    let s = py_strip(&py_str(&name)).to_string();
    if s.is_empty() {
        return Ok(true);
    }
    if let Some(aid_value) = &appid
        && !aid_value.is_null()
    {
        let aid = py_strip(&py_str(aid_value)).to_string();
        if !aid.is_empty() && s == aid {
            return Ok(true);
        }
    }
    Ok(placeholder_name_re().is_match(&s))
}

/// Port of `is_demo_game_name` (`src/utils/library_rules.py:44`).
pub fn is_demo_game_name(name: Value) -> Result<bool, String> {
    if !py_truthy(&name) {
        return Ok(false);
    }
    let s = py_strip(&py_str(&name)).to_string();
    if s.is_empty() {
        return Ok(false);
    }
    Ok(demo_suffix_re().is_match(&s))
}
