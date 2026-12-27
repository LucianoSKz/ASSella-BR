//! The Rust port of `src/utils/atom_pending.py` (`_read_acf`).
//!
//! Return `Err` where the source throws or raises: the caller gets an error there too.

#![forbid(unsafe_code)]

use regex::Regex;
use serde_json::{Map, Value};

fn parse_bytes(raw: &[u8]) -> String {
    // Python `open(..., errors="ignore")`: drop invalid UTF-8.
    let mut out = String::new();
    let mut rest = raw;
    loop {
        match std::str::from_utf8(rest) {
            Ok(text) => {
                out.push_str(text);
                break;
            }
            Err(error) => {
                let valid = error.valid_up_to();
                if let Ok(text) = std::str::from_utf8(&rest[..valid]) {
                    out.push_str(text);
                }
                let skip = error.error_len().unwrap_or(rest.len() - valid);
                rest = &rest[valid + skip..];
                if rest.is_empty() {
                    break;
                }
            }
        }
    }
    out
}

fn pattern() -> Result<Regex, String> {
    // `^\s*"(\w+)"\s+"([^"]*)"` multiline; `\w` is Unicode word characters in Python.
    Regex::new(r#"(?m)^[\s\x1c-\x1f]*"([\p{L}\p{N}_]+)"[\s\x1c-\x1f]+"([^"]*)""#)
        .map_err(|error| error.to_string())
}

/// Port of `_read_acf` (`src/utils/atom_pending.py:29`).
pub fn _read_acf(path: String) -> Result<Value, String> {
    let mut map = Map::new();
    if path.contains('\0') {
        return Err("ValueError: embedded null byte".to_string());
    }
    let raw = match std::fs::read(&path) {
        Ok(bytes) => bytes,
        Err(_) => return Ok(Value::Object(map)),
    };
    let text = parse_bytes(&raw);
    let re = pattern()?;
    for caps in re.captures_iter(&text) {
        let key = caps.get(1).map(|m| m.as_str()).unwrap_or("");
        let value = caps.get(2).map(|m| m.as_str()).unwrap_or("");
        map.entry(key.to_string())
            .or_insert_with(|| Value::String(value.to_string()));
    }
    Ok(Value::Object(map))
}
