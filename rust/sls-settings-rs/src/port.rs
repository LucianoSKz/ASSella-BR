//! The Rust port of `src/utils/yaml/sls_settings.py` (`format_value`).
//!
//! Return `Err` where the source throws or raises: the caller gets an error there too.

#![forbid(unsafe_code)]

use serde_json::{Map, Value};

fn py_type_name(value: &Value) -> &'static str {
    match value {
        Value::Null => "NoneType",
        Value::Bool(_) => "bool",
        Value::Number(n) => {
            if n.is_f64() {
                "float"
            } else {
                "int"
            }
        }
        Value::String(_) => "str",
        Value::Array(_) => "list",
        Value::Object(map) => {
            if map.contains_key("$int") {
                "int"
            } else if map.contains_key("$float") || map.contains_key("$num") {
                "float"
            } else if map.contains_key("$tuple") {
                "tuple"
            } else if map.contains_key("$undefined") {
                "NoneType"
            } else {
                "dict"
            }
        }
    }
}

fn py_truthy(value: &Value) -> bool {
    match value {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|f| f != 0.0),
        Value::String(s) => !s.is_empty(),
        Value::Array(items) => !items.is_empty(),
        Value::Object(map) => {
            if let Some(inner) = map.get("$int").and_then(Value::as_str) {
                return inner.trim_start_matches('-').chars().any(|c| c != '0');
            }
            if let Some(inner) = map.get("$float").and_then(Value::as_str) {
                return inner
                    .parse::<f64>()
                    .map(|f| f != 0.0)
                    .unwrap_or(inner != "0");
            }
            if map.contains_key("$undefined") {
                return false;
            }
            if let Some(items) = map.get("$tuple").and_then(Value::as_array) {
                return !items.is_empty();
            }
            !map.is_empty()
        }
    }
}

fn py_exponent(exp: i32) -> String {
    if exp < 0 {
        format!("e-{:02}", -exp)
    } else {
        format!("e+{:02}", exp)
    }
}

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
    let neg = x.is_sign_negative() && x != 0.0;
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
            c if (c as u32) < 0x20 || c as u32 == 0x7f => {
                out.push_str(&format!("\\x{:02x}", c as u32));
            }
            c => out.push(c),
        }
    }
    out.push(quote);
    out
}

fn py_repr(value: &Value) -> String {
    match value {
        Value::String(s) => py_repr_str(s),
        _ => py_str(value),
    }
}

fn py_str(value: &Value) -> String {
    match value {
        Value::Null => "None".to_string(),
        Value::Bool(true) => "True".to_string(),
        Value::Bool(false) => "False".to_string(),
        Value::Number(n) => {
            if let Some(i) = n.as_i64() {
                i.to_string()
            } else if let Some(u) = n.as_u64() {
                u.to_string()
            } else {
                py_float_repr(n.as_f64().unwrap_or(0.0))
            }
        }
        Value::String(s) => s.clone(),
        Value::Array(items) => {
            let parts: Vec<String> = items.iter().map(py_repr).collect();
            format!("[{}]", parts.join(", "))
        }
        Value::Object(map) => {
            if let Some(inner) = map.get("$int").and_then(Value::as_str) {
                return inner.to_string();
            }
            if let Some(inner) = map.get("$float").and_then(Value::as_str) {
                return inner.to_string();
            }
            if let Some(inner) = map.get("$num").and_then(Value::as_str) {
                return inner.to_string();
            }
            if map.contains_key("$undefined") {
                return "None".to_string();
            }
            if let Some(items) = map.get("$tuple").and_then(Value::as_array) {
                let parts: Vec<String> = items.iter().map(py_repr).collect();
                if parts.len() == 1 {
                    return format!("({},)", parts[0]);
                }
                return format!("({})", parts.join(", "));
            }
            let parts: Vec<String> = map
                .iter()
                .map(|(k, v)| format!("{}: {}", py_repr_str(k), py_repr(v)))
                .collect();
            format!("{{{}}}", parts.join(", "))
        }
    }
}

fn parse_int_text(text: &str) -> Option<String> {
    let with_sign = text.trim();
    // Python `int()` rejects embedded whitespace.
    let (neg, digits) = match with_sign.strip_prefix('-') {
        Some(rest) => (true, rest),
        None => match with_sign.strip_prefix('+') {
            Some(rest) => (false, rest),
            None => (false, with_sign),
        },
    };
    if digits.is_empty() {
        return None;
    }
    let filtered: String = digits.chars().filter(|c| *c != '_').collect();
    if filtered.is_empty() || !filtered.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    // Python allows single underscores between digits only; approximate check.
    if digits.starts_with('_') || digits.ends_with('_') || digits.contains("__") {
        return None;
    }
    let stripped = filtered.trim_start_matches('0');
    let body = if stripped.is_empty() { "0" } else { stripped };
    if neg && body != "0" {
        Some(format!("-{body}"))
    } else {
        Some(body.to_string())
    }
}

fn py_int(value: &Value) -> Result<String, String> {
    match value {
        Value::Bool(b) => Ok(if *b { "1" } else { "0" }.to_string()),
        Value::Number(n) => {
            if let Some(i) = n.as_i64() {
                Ok(i.to_string())
            } else if let Some(u) = n.as_u64() {
                Ok(u.to_string())
            } else {
                let f = n.as_f64().unwrap_or(0.0);
                if f.is_nan() {
                    return Err("ValueError: cannot convert float NaN to integer".to_string());
                }
                if f.is_infinite() {
                    return Err("OverflowError: cannot convert float infinity to integer".to_string());
                }
                let t = f.trunc();
                if t.abs() < 9.0e18 {
                    Ok((t as i64).to_string())
                } else {
                    Ok(format!("{t:.0}"))
                }
            }
        }
        Value::String(s) => parse_int_text(s).ok_or_else(|| {
            format!("ValueError: invalid literal for int() with base 10: {}", py_repr_str(s))
        }),
        Value::Object(map) => {
            if let Some(inner) = map.get("$int").and_then(Value::as_str) {
                return parse_int_text(inner).ok_or_else(|| format!(
                    "ValueError: invalid literal for int() with base 10: {}",
                    py_repr_str(inner)
                ));
            }
            if let Some(inner) = map.get("$float").and_then(Value::as_str) {
                let f = inner
                    .parse::<f64>()
                    .map_err(|_| "ValueError: invalid float".to_string())?;
                return py_int(&Value::Number(serde_json::Number::from_f64(f).ok_or("ERR")?));
            }
            Err(format!(
                "TypeError: int() argument must be a string, a bytes-like object or a real number, not '{}'",
                py_type_name(value)
            ))
        }
        Value::Null => Err(
            "TypeError: int() argument must be a string, a bytes-like object or a real number, not 'NoneType'".to_string(),
        ),
        Value::Array(_) => Err(format!(
            "TypeError: int() argument must be a string, a bytes-like object or a real number, not '{}'",
            py_type_name(value)
        )),
    }
}

fn attr_kind(setting: &Value) -> Result<String, String> {
    let Value::Object(map) = setting else {
        return Err(format!(
            "AttributeError: '{}' object has no attribute 'kind'",
            py_type_name(setting)
        ));
    };
    let attrs: Option<&Map<String, Value>> = if map.contains_key("$object") {
        map.get("attrs").and_then(Value::as_object)
    } else {
        None
    };
    let Some(attrs) = attrs else {
        return Err(format!(
            "AttributeError: '{}' object has no attribute 'kind'",
            py_type_name(setting)
        ));
    };
    match attrs.get("kind") {
        Some(Value::String(s)) => Ok(s.clone()),
        Some(other) => Ok(py_str(other)),
        None => Err("AttributeError: 'SlsSetting' object has no attribute 'kind'".to_string()),
    }
}

/// Port of `format_value` (`src/utils/yaml/sls_settings.py:164`).
pub fn format_value(setting: Value, value: Value) -> Result<String, String> {
    let kind = attr_kind(&setting)?;
    if kind == "bool" {
        return Ok(if py_truthy(&value) { "yes" } else { "no" }.to_string());
    }
    if kind == "int" {
        return py_int(&value);
    }
    if kind == "hex" {
        let text = py_int(&value)?;
        let n: i128 = text
            .parse()
            .map_err(|_| format!("ValueError: invalid literal for int() with base 10: {text}"))?;
        return Ok(if n < 0 {
            format!("-0x{:x}", n.unsigned_abs())
        } else {
            format!("0x{n:x}")
        });
    }
    let text = if matches!(value, Value::Null) {
        String::new()
    } else {
        py_str(&value)
    };
    if text.contains('\n') || text.contains('\r') {
        return Err("ValueError: Line breaks are not allowed here.".to_string());
    }
    let escaped = text.replace('\\', "\\\\").replace('"', "\\\"");
    Ok(format!("\"{escaped}\""))
}
