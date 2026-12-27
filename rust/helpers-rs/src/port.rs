//! The Rust port of `src/utils/helpers.py` (pure helpers).
//!
//! Return `Err` where the source throws or raises: the caller gets an error there too.

#![forbid(unsafe_code)]

use serde_json::Value;

fn py_float(value: &Value) -> Result<f64, String> {
    match value {
        Value::Number(n) => n
            .as_f64()
            .ok_or_else(|| "TypeError: must be a number".to_string()),
        Value::Object(map) if map.len() == 1 => {
            if let Some(text) = map.get("$int").and_then(Value::as_str) {
                let f = text
                    .trim()
                    .parse::<f64>()
                    .map_err(|_| "ValueError: invalid int".to_string())?;
                if f.is_infinite() {
                    return Err("OverflowError: int too large to convert to float".to_string());
                }
                return Ok(f);
            }
            Err("TypeError: must be a number".to_string())
        }
        _ => Err("TypeError: must be a number".to_string()),
    }
}

/// Port of `format_bytes` (`src/utils/helpers.py:57`).
pub fn format_bytes(num_bytes: Value) -> Result<String, String> {
    let Ok(num) = py_float(&num_bytes) else {
        return Ok(String::new());
    };
    let kib = 1024.0f64;
    if num >= kib.powi(4) {
        return Ok(format!("{:.2} TB", num / kib.powi(4)));
    }
    if num >= kib.powi(3) {
        return Ok(format!("{:.2} GB", num / kib.powi(3)));
    }
    if num >= kib.powi(2) {
        return Ok(format!("{:.1} MB", num / kib.powi(2)));
    }
    if num >= kib {
        return Ok(format!("{:.1} KB", num / kib));
    }
    Ok(format!("{} B", num.trunc() as i64))
}
