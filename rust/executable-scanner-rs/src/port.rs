//! The Rust port of `src/utils/executable_scanner.py`.
//!
//! Replace each `unimplemented!` with the port of the source function. Return `Err` where
//! the source throws or raises: the caller gets an error there too. After changing a
//! signature, run `rust-anything refresh` to regenerate the bindings. `rust-anything diff` checks
//! behavior against what the source recorded.

#![forbid(unsafe_code)]

use serde_json::Value;

const IGNORED_EXE_PREFIXES: &[&str] = &[
    "unitycrashhandler",
    "crashreportclient",
    "dxsetup",
    "vcredist",
    "dotnet",
    "easyanticheat",
    "eac_",
    "unins",
    "uninstall",
    "cleanup",
    "vc_redist",
    "dotnetfx",
    "physx",
    "setup_",
];

const KB: &str = "1024";
const MB: &str = "1048576";
const GB: &str = "1073741824";

fn py_lower(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        for lower in c.to_lowercase() {
            out.push(lower);
        }
    }
    out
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

enum PyNumber {
    Bool(bool),
    Int { negative: bool, digits: String },
    Float(f64),
}

fn canonical_int(text: &str) -> Option<(bool, String)> {
    let trimmed = text.trim();
    let (negative, rest) = if let Some(rest) = trimmed.strip_prefix('-') {
        (true, rest)
    } else if let Some(rest) = trimmed.strip_prefix('+') {
        (false, rest)
    } else {
        (false, trimmed)
    };
    if rest.is_empty() || !rest.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let digits = rest.trim_start_matches('0');
    let digits = if digits.is_empty() { "0" } else { digits };
    Some((negative && digits != "0", digits.to_string()))
}

fn number_from_value(value: &Value) -> Result<PyNumber, String> {
    match value {
        Value::Bool(flag) => Ok(PyNumber::Bool(*flag)),
        Value::Number(number) => {
            if let Some(i) = number.as_i64() {
                let negative = i < 0;
                let digits = i.unsigned_abs().to_string();
                return Ok(PyNumber::Int { negative, digits });
            }
            if let Some(u) = number.as_u64() {
                return Ok(PyNumber::Int {
                    negative: false,
                    digits: u.to_string(),
                });
            }
            if let Some(f) = number.as_f64() {
                return Ok(PyNumber::Float(f));
            }
            Err("TypeError: '<' not supported between instances of 'int' and 'int'".to_string())
        }
        Value::Object(map) if map.len() == 1 => {
            if let Some(Value::String(text)) = map.get("$int")
                && let Some((negative, digits)) = canonical_int(text)
            {
                return Ok(PyNumber::Int { negative, digits });
            }
            if let Some(Value::String(text)) = map.get("$num") {
                let f = match text.as_str() {
                    "NaN" => f64::NAN,
                    "Infinity" => f64::INFINITY,
                    "-Infinity" => f64::NEG_INFINITY,
                    "-0" => -0.0,
                    other => other.parse::<f64>().unwrap_or(f64::NAN),
                };
                return Ok(PyNumber::Float(f));
            }
            if let Some(Value::String(text)) = map.get("$decimal")
                && let Ok(f) = text.parse::<f64>()
            {
                return Ok(PyNumber::Float(f));
            }
            if map.contains_key("$path") || map.contains_key("$bytes") {
                let kind = if map.contains_key("$path") {
                    "PosixPath"
                } else {
                    "bytes"
                };
                return Err(format!(
                    "TypeError: '<' not supported between instances of '{kind}' and 'int'"
                ));
            }
            Err("TypeError: '<' not supported between instances of 'dict' and 'int'".to_string())
        }
        Value::Null => Err(
            "TypeError: '<' not supported between instances of 'NoneType' and 'int'".to_string(),
        ),
        Value::String(_) => {
            Err("TypeError: '<' not supported between instances of 'str' and 'int'".to_string())
        }
        Value::Array(_) => {
            Err("TypeError: '<' not supported between instances of 'list' and 'int'".to_string())
        }
        Value::Object(_) => {
            Err("TypeError: '<' not supported between instances of 'dict' and 'int'".to_string())
        }
    }
}

fn cmp_mag(digits: &str, threshold: &str) -> std::cmp::Ordering {
    digits
        .len()
        .cmp(&threshold.len())
        .then_with(|| digits.cmp(threshold))
}

fn decimal_digits_to_f64(digits: &str) -> Result<f64, String> {
    match digits.parse::<f64>() {
        Ok(value) if value.is_finite() => Ok(value),
        _ => Err("OverflowError: integer division result too large for a float".to_string()),
    }
}

fn format_fixed(value: f64, precision: usize) -> String {
    let rendered = if precision == 1 {
        format!("{value:.1}")
    } else {
        format!("{value:.2}")
    };
    if value.is_nan() {
        "nan".to_string()
    } else {
        rendered
    }
}

/// Port of `format_size` (`src/utils/executable_scanner.py:51`).
pub fn format_size(size_bytes: Value) -> Result<String, String> {
    match number_from_value(&size_bytes)? {
        PyNumber::Bool(flag) => Ok(format!("{} B", if flag { "True" } else { "False" })),
        PyNumber::Int { negative, digits } => {
            if negative || cmp_mag(&digits, KB).is_lt() {
                if negative {
                    return Ok(format!("-{digits} B"));
                }
                return Ok(format!("{digits} B"));
            }
            if cmp_mag(&digits, MB).is_lt() {
                let value = decimal_digits_to_f64(&digits)? / 1024.0;
                return Ok(format!("{} KB", format_fixed(value, 1)));
            }
            if cmp_mag(&digits, GB).is_lt() {
                let value = decimal_digits_to_f64(&digits)? / (1024.0 * 1024.0);
                return Ok(format!("{} MB", format_fixed(value, 1)));
            }
            let value = decimal_digits_to_f64(&digits)? / (1024.0 * 1024.0 * 1024.0);
            Ok(format!("{} GB", format_fixed(value, 2)))
        }
        PyNumber::Float(value) => {
            if value < 1024.0 {
                return Ok(format!("{} B", py_float_repr(value)));
            }
            if value < (1024.0 * 1024.0) {
                return Ok(format!("{} KB", format_fixed(value / 1024.0, 1)));
            }
            if value < (1024.0 * 1024.0 * 1024.0) {
                return Ok(format!("{} MB", format_fixed(value / (1024.0 * 1024.0), 1)));
            }
            Ok(format!(
                "{} GB",
                format_fixed(value / (1024.0 * 1024.0 * 1024.0), 2)
            ))
        }
    }
}

/// Port of `is_ignored_exe` (`src/utils/executable_scanner.py:63`).
pub fn is_ignored_exe(filename: String) -> Result<bool, String> {
    let lower = py_lower(&filename);
    if !lower.ends_with(".exe") {
        return Ok(true);
    }
    Ok(IGNORED_EXE_PREFIXES
        .iter()
        .any(|prefix| lower.starts_with(prefix)))
}
