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

const DECIMAL_RANGES: &str = "48-57,1632-1641,1776-1785,1984-1993,2406-2415,2534-2543,2662-2671,2790-2799,2918-2927,3046-3055,3174-3183,3302-3311,3430-3439,3558-3567,3664-3673,3792-3801,3872-3881,4160-4169,4240-4249,6112-6121,6160-6169,6470-6479,6608-6617,6784-6793,6800-6809,6992-7001,7088-7097,7232-7241,7248-7257,42528-42537,43216-43225,43264-43273,43472-43481,43504-43513,43600-43609,44016-44025,65296-65305,66720-66729,68912-68921,68928-68937,69734-69743,69872-69881,69942-69951,70096-70105,70384-70393,70736-70745,70864-70873,71248-71257,71360-71369,71376-71395,71472-71481,71904-71913,72016-72025,72688-72697,72784-72793,73040-73049,73120-73129,73552-73561,90416-90425,92768-92777,92864-92873,93008-93017,93552-93561,118000-118009,120782-120831,123200-123209,123632-123641,124144-124153,124401-124410,125264-125273,130032-130041";

fn decimal_digit(c: char) -> Option<u8> {
    let cp = c as u32;
    for part in DECIMAL_RANGES.split(',') {
        if let Some((a, b)) = part.split_once('-') {
            let a: u32 = a.parse().ok()?;
            let b: u32 = b.parse().ok()?;
            if (a..=b).contains(&cp) {
                return Some((cp - a) as u8);
            }
        }
    }
    None
}

fn py_isspace(c: char) -> bool {
    c.is_whitespace() || ('\u{1c}'..='\u{1f}').contains(&c)
}

fn py_strip(text: &str) -> &str {
    text.trim_matches(py_isspace)
}

fn py_lower(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        for lower in c.to_lowercase() {
            out.push(lower);
        }
    }
    out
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

/// Python `int(text)` for strings, returning (negative, canonical decimal digits).
fn parse_py_int(text: &str) -> Option<(bool, String)> {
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
    Some((negative, digits))
}

fn normalize_digits(negative: bool, digits: &str) -> (bool, String) {
    let trimmed = digits.trim_start_matches('0');
    let digits = if trimmed.is_empty() { "0" } else { trimmed };
    (negative && digits != "0", digits.to_string())
}

fn py_int(value: &Value) -> Option<(bool, String)> {
    match value {
        Value::Bool(flag) => Some((false, if *flag { "1" } else { "0" }.to_string())),
        Value::Number(number) => {
            if let Some(i) = number.as_i64() {
                let negative = i < 0;
                return Some(normalize_digits(negative, &i.unsigned_abs().to_string()));
            }
            if let Some(u) = number.as_u64() {
                return Some(normalize_digits(false, &u.to_string()));
            }
            let f = number.as_f64()?;
            if !f.is_finite() {
                return None;
            }
            Some(normalize_digits(
                f < 0.0,
                &format!("{:.0}", f.trunc().abs()),
            ))
        }
        Value::String(text) => {
            let (negative, digits) = parse_py_int(text)?;
            Some(normalize_digits(negative, &digits))
        }
        Value::Object(map) => {
            if let Some(inner) = map.get("$int").and_then(Value::as_str) {
                let (negative, digits) = parse_py_int(inner)?;
                Some(normalize_digits(negative, &digits))
            } else if let Some(inner) = map.get("$float").and_then(Value::as_str) {
                let f = inner.parse::<f64>().ok()?;
                if !f.is_finite() {
                    return None;
                }
                Some(normalize_digits(
                    f < 0.0,
                    &format!("{:.0}", f.trunc().abs()),
                ))
            } else if let Some(inner) = map.get("$num").and_then(Value::as_str) {
                let f = match inner {
                    "NaN" | "Infinity" | "-Infinity" => return None,
                    "-0" => -0.0,
                    other => other.parse::<f64>().ok()?,
                };
                if !f.is_finite() {
                    return None;
                }
                Some(normalize_digits(
                    f < 0.0,
                    &format!("{:.0}", f.trunc().abs()),
                ))
            } else if let Some(inner) = map.get("$decimal").and_then(Value::as_str) {
                let f = inner.parse::<f64>().ok()?;
                if !f.is_finite() {
                    return None;
                }
                Some(normalize_digits(
                    f < 0.0,
                    &format!("{:.0}", f.trunc().abs()),
                ))
            } else if let Some(items) = map.get("$bytes").and_then(Value::as_array) {
                let bytes: Option<Vec<u8>> = items
                    .iter()
                    .map(|v| v.as_u64().and_then(|b| u8::try_from(b).ok()))
                    .collect();
                let bytes = bytes?;
                let text = String::from_utf8(bytes).ok()?;
                let (negative, digits) = parse_py_int(&text)?;
                Some(normalize_digits(negative, &digits))
            } else {
                None
            }
        }
        _ => None,
    }
}

fn format_size_impl(size_bytes: &Value) -> Result<String, String> {
    if !py_truthy(size_bytes) {
        return Ok("0.00 B".to_string());
    }
    let Some((negative, digits)) = py_int(size_bytes) else {
        return Ok("Unknown".to_string());
    };
    if negative || digits == "0" {
        return Ok("0.00 B".to_string());
    }
    // Python compares the arbitrary-precision int with 1024.0, then divides by a float,
    // which raises OverflowError when the int cannot become an f64 (caught → "Unknown").
    let mut value: f64 = digits.parse::<f64>().ok().unwrap_or(f64::INFINITY);
    if !value.is_finite() {
        return Ok("Unknown".to_string());
    }
    if value < 1024.0 {
        return Ok(format!("{value:.2} B"));
    }
    for unit in ["KiB", "MiB", "GiB", "TiB"] {
        value /= 1024.0;
        if value < 1024.0 {
            return Ok(format!("{value:.2} {unit}"));
        }
    }
    value /= 1024.0;
    Ok(format!("{value:.2} PiB"))
}

/// Port of `format_size` (`src/utils/executable_scanner.py:51`).
pub fn format_size(size_bytes: Value) -> Result<String, String> {
    format_size_impl(&size_bytes)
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
