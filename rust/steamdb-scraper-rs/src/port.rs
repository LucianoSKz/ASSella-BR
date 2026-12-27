//! The Rust port of `src/core/steamdb_scraper.py` (`_looks_rate_limited`, `parse_size_to_bytes`).
//!
//! Return `Err` where the source throws or raises: the caller gets an error there too.

#![forbid(unsafe_code)]

use serde_json::Value;

// Start code points of the ten-digit blocks `str.isdecimal()` / `\d` (Unicode Nd), from the
// running interpreter: zero of each block is the start, so the value is the offset.
const DECIMAL_BLOCKS: &[u32] = &[
    48, 1632, 1776, 1984, 2406, 2534, 2662, 2790, 2918, 3046, 3174, 3302, 3430, 3558, 3664, 3792,
    3872, 4160, 4240, 6112, 6160, 6470, 6608, 6784, 6800, 6992, 7088, 7232, 7248, 42528, 43216,
    43264, 43472, 43504, 43600, 44016, 65296, 66720, 68912, 69734, 69872, 69942, 70096, 70384,
    70736, 70864, 71248, 71360, 71472, 71904, 72016, 72784, 73040, 73120, 73552, 92768, 92864,
    93008, 120782, 120792, 120802, 120812, 120822, 123200, 123632, 124144, 125264, 130032,
];

const RATE_LIMIT_MARKERS: &[&str] = &[
    "too many requests",
    "rate limited",
    "you are being rate limited",
    "error 1015",
];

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

fn ascii_lower_contains(haystack: &str, needle: &str) -> bool {
    let lower: String = haystack
        .chars()
        .map(|c| {
            if c.is_ascii_uppercase() {
                c.to_ascii_lowercase()
            } else {
                c
            }
        })
        .collect();
    lower.contains(needle)
}

/// Port of `_looks_rate_limited` (`src/core/steamdb_scraper.py:639`).
pub fn _looks_rate_limited(status: Value, text: String) -> Result<bool, String> {
    let is_429 = match &status {
        Value::Number(n) => n.as_f64() == Some(429.0),
        Value::Object(map) => map
            .get("$int")
            .and_then(Value::as_str)
            .is_some_and(|s| s == "429"),
        _ => false,
    };
    if is_429 {
        return Ok(true);
    }
    let low: String = text.chars().take(4000).collect::<String>().to_lowercase();
    Ok(RATE_LIMIT_MARKERS.iter().any(|m| low.contains(m)))
}

/// Python `float()` on a `[\d.]+` match, mapped to f64 (None where it raises).
fn py_float(text: &str) -> Option<f64> {
    let mut plain = String::new();
    let mut dots = 0;
    for c in text.chars() {
        if c == '.' {
            dots += 1;
            if dots > 1 {
                return None;
            }
            plain.push('.');
        } else {
            plain.push(char::from(b'0' + decimal_value(c)? as u8));
        }
    }
    if plain == "." {
        return None;
    }
    if plain.starts_with('.') {
        plain.insert(0, '0');
    }
    if plain.ends_with('.') {
        plain.push('0');
    }
    plain.parse::<f64>().ok()
}

/// Port of `parse_size_to_bytes` (`src/core/steamdb_scraper.py:1324`).
pub fn parse_size_to_bytes(size_str: String) -> Result<i64, String> {
    if size_str.is_empty() || ascii_lower_contains(&size_str, "no size") {
        return Ok(0);
    }
    let stripped = py_strip(&size_str);
    let mut chars = stripped.chars().peekable();
    let mut number = String::new();
    while let Some(&c) = chars.peek() {
        if c == '.' || decimal_value(c).is_some() {
            number.push(c);
            chars.next();
        } else {
            break;
        }
    }
    if number.is_empty() {
        return Ok(0);
    }
    while let Some(&c) = chars.peek() {
        if py_isspace(c) {
            chars.next();
        } else {
            break;
        }
    }
    let mut unit = String::new();
    while let Some(&c) = chars.peek() {
        if c.is_ascii_alphabetic() {
            unit.push(c.to_ascii_lowercase());
            chars.next();
        } else {
            break;
        }
    }
    if unit.is_empty() {
        return Ok(0);
    }
    let Some(val) = py_float(&number) else {
        return Ok(0);
    };
    let mult: u64 = match unit.as_str() {
        "b" => 1,
        "kb" => 1000,
        "kib" => 1024,
        "mb" => 1000 * 1000,
        "mib" => 1024 * 1024,
        "gb" => 1000 * 1000 * 1000,
        "gib" => 1024 * 1024 * 1024,
        "tb" | "tib" => 1024 * 1024 * 1024 * 1024,
        _ => 1,
    };
    let product = val * mult as f64;
    if !product.is_finite()
        || product >= 9_223_372_036_854_775_808.0
        || product <= -9_223_372_036_854_775_808.0
    {
        // Python `int(product)` on inf/nan raises OverflowError/ValueError, caught by the caller.
        if !product.is_finite() {
            return Ok(0);
        }
        return Err("OverflowError: int too large to convert to int64".to_string());
    }
    Ok(product as i64)
}
