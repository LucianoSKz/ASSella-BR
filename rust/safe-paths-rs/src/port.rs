//! The Rust port of `src/utils/safe_paths.py`.
//!
//! Return `Err` where the source throws or raises: the caller gets an error there too.

#![forbid(unsafe_code)]

use serde_json::{Map, Value};
use sha2::{Digest, Sha256};

const MAX_COMPONENT_LEN: i64 = 100;

fn py_isspace(c: char) -> bool {
    c.is_whitespace() || ('\u{1c}'..='\u{1f}').contains(&c)
}

fn sha256_hex(text: &str) -> String {
    let digest = Sha256::digest(text.as_bytes());
    let mut out = String::with_capacity(64);
    for byte in digest {
        out.push_str(&format!("{byte:02x}"));
    }
    out
}

fn py_exponent(e: i32) -> String {
    if e < 0 {
        format!("e-{:02}", -e)
    } else {
        format!("e+{:02}", e)
    }
}

/// Shortest round-trip float repr with Python exponent thresholds.
fn py_float_repr(x: f64) -> String {
    if x.is_nan() {
        return "nan".to_string();
    }
    if x.is_infinite() {
        return if x > 0.0 {
            "inf".to_string()
        } else {
            "-inf".to_string()
        };
    }
    let neg = x.is_sign_negative() && !(x == 0.0);
    if x == 0.0 {
        return if neg {
            "-0.0".to_string()
        } else {
            "0.0".to_string()
        };
    }
    let sci = format!("{:e}", x.abs());
    let (mant, exp_str) = sci.split_once('e').unwrap_or((sci.as_str(), "0"));
    let exp: i32 = exp_str.parse().unwrap_or(0);
    let digits: String = mant.chars().filter(|c| *c != '.').collect();
    let digits = digits.trim_end_matches('0');
    let digits = if digits.is_empty() { "0" } else { digits };
    let body = if !(-4..16).contains(&exp) {
        let mut out = String::from(&digits[..1]);
        let rest = &digits[1..];
        if !rest.is_empty() {
            out.push('.');
            out.push_str(rest);
        }
        out.push_str(&py_exponent(exp));
        out
    } else {
        let point_pos = exp + 1;
        if point_pos <= 0 {
            let mut out = String::from("0.");
            for _ in 0..(-point_pos) {
                out.push('0');
            }
            out.push_str(digits);
            out
        } else {
            let plen = point_pos as usize;
            if plen >= digits.len() {
                let mut out = digits.to_string();
                for _ in 0..(plen - digits.len()) {
                    out.push('0');
                }
                out.push_str(".0");
                out
            } else {
                let mut out = String::from(&digits[..plen]);
                out.push('.');
                out.push_str(&digits[plen..]);
                out
            }
        }
    };
    if neg { format!("-{body}") } else { body }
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
            if number.is_f64() {
                py_float_repr(number.as_f64().unwrap_or(f64::NAN))
            } else if let Some(i) = number.as_i64() {
                i.to_string()
            } else if let Some(u) = number.as_u64() {
                u.to_string()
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
                    _ => {}
                }
            }
            let parts: Vec<String> = map
                .iter()
                .map(|(k, v)| format!("{}: {}", py_repr(&Value::String(k.clone())), py_repr(v)))
                .collect();
            format!("{{{}}}", parts.join(", "))
        }
    }
}

fn py_repr(value: &Value) -> String {
    match value {
        Value::String(text) => py_repr_str(text),
        Value::Object(map) if map.len() == 1 && map.contains_key("$utf16") => {
            if let Some(Value::Array(items)) = map.get("$utf16") {
                return py_repr_str(&decode_utf16_items(items));
            }
            py_str(value)
        }
        Value::Object(map) if map.len() == 1 && map.contains_key("$codepoints") => {
            if let Some(Value::Array(items)) = map.get("$codepoints") {
                return py_repr_str(&decode_codepoints(items));
            }
            py_str(value)
        }
        other => py_str(other),
    }
}

fn raw_string(value: &Value) -> String {
    if value.is_null() {
        return String::new();
    }
    py_str(value)
}

fn max_len_number(value: &Value) -> Result<f64, String> {
    match value {
        Value::Null => Ok(MAX_COMPONENT_LEN as f64),
        Value::Bool(flag) => Ok(if *flag { 1.0 } else { 0.0 }),
        Value::Number(number) => number
            .as_f64()
            .ok_or_else(|| "TypeError: max_len must be a number".to_string()),
        Value::Object(map) if map.len() == 1 => {
            if let Some(text) = map.get("$int").and_then(Value::as_str) {
                let text = text.trim();
                if text.starts_with('-') {
                    return Ok(f64::NEG_INFINITY);
                }
                if text.len() > 19
                    || text
                        .parse::<i128>()
                        .map(|v| v > i64::MAX as i128)
                        .unwrap_or(false)
                {
                    return Ok(f64::INFINITY);
                }
                return text
                    .parse::<i64>()
                    .map(|v| v as f64)
                    .map_err(|_| "TypeError: max_len must be a number".to_string());
            }
            if let Some(text) = map.get("$num").and_then(Value::as_str) {
                return Ok(match text {
                    "NaN" => f64::NAN,
                    "Infinity" => f64::INFINITY,
                    "-Infinity" => f64::NEG_INFINITY,
                    "-0" => -0.0,
                    other => other.parse::<f64>().unwrap_or(f64::NAN),
                });
            }
            Err("TypeError: max_len must be a number".to_string())
        }
        _ => Err("TypeError: max_len must be a number".to_string()),
    }
}

/// Port of `safe_path_component` (`src/utils/safe_paths.py:34`).
///
/// `fallback_prefix` defaults to `"item"` in the source.
///
/// `max_len` defaults to `_MAX_COMPONENT_LEN` in the source.
pub fn safe_path_component(
    value: serde_json::Value,
    fallback_prefix: String,
    max_len: Option<serde_json::Value>,
) -> Result<String, String> {
    let raw = raw_string(&value);
    let digest = sha256_hex(&raw);
    let cleaned: String = raw
        .chars()
        .map(|ch| {
            if "<>:\"/\\|?*".contains(ch) || py_isspace(ch) || (ch as u32) < 32 {
                '_'
            } else {
                ch
            }
        })
        .collect();
    let cleaned = cleaned.trim_matches(|c| c == '.' || c == ' ');
    if cleaned.is_empty() {
        return Ok(format!("{fallback_prefix}_{}", &digest[..16]));
    }
    let max_len = match max_len {
        Some(value) => max_len_number(&value)?,
        None => MAX_COMPONENT_LEN as f64,
    };
    let chars: Vec<char> = cleaned.chars().collect();
    if (chars.len() as f64) > max_len {
        let bound = max_len - 17.0;
        let keep = if bound.is_nan() {
            0
        } else if bound >= chars.len() as f64 {
            chars.len()
        } else if bound >= 0.0 {
            bound as usize
        } else {
            let from_end = (-bound) as usize;
            chars.len().saturating_sub(from_end)
        };
        let prefix: String = chars[..keep.min(chars.len())].iter().collect();
        return Ok(format!("{prefix}_{}", &digest[..12]));
    }
    Ok(cleaned.to_string())
}
