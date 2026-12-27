//! The Rust port of `src/utils/color_utils.py` (pure WCAG color math).
//!
//! Return `Err` where the source throws or raises: the caller gets an error there too.

#![forbid(unsafe_code)]

use serde_json::Value;

fn py_isspace(c: char) -> bool {
    c.is_whitespace() || ('\u{1c}'..='\u{1f}').contains(&c)
}

fn py_strip(text: &str) -> &str {
    text.trim_matches(py_isspace)
}

fn py_lstrip_hash(text: &str) -> &str {
    text.trim_start_matches('#')
}

fn py_truthy(value: &Value) -> bool {
    match value {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|f| f != 0.0),
        Value::String(s) => !s.is_empty(),
        Value::Array(items) => !items.is_empty(),
        Value::Object(map) => !map.is_empty(),
    }
}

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
        Value::Object(_) => "dict",
    }
}

fn to_f64(value: &Value) -> Result<f64, String> {
    match value {
        Value::Null => {
            Err("TypeError: unsupported operand type(s) for /: 'NoneType' and 'float'".to_string())
        }
        Value::Bool(b) => Ok(if *b { 1.0 } else { 0.0 }),
        Value::Number(n) => n
            .as_f64()
            .ok_or_else(|| "TypeError: unsupported operand type".to_string()),
        Value::String(_) => {
            Err("TypeError: unsupported operand type(s) for /: 'str' and 'float'".to_string())
        }
        Value::Array(_) => {
            Err("TypeError: unsupported operand type(s) for /: 'list' and 'float'".to_string())
        }
        Value::Object(_) => {
            Err("TypeError: unsupported operand type(s) for /: 'dict' and 'float'".to_string())
        }
    }
}

fn py_unpack3(value: &Value) -> Result<(Value, Value, Value), String> {
    match value {
        Value::Array(items) => {
            if items.len() == 3 {
                Ok((items[0].clone(), items[1].clone(), items[2].clone()))
            } else {
                Err(format!(
                    "ValueError: not enough values to unpack (expected 3, got {})",
                    items.len()
                ))
            }
        }
        Value::String(text) => {
            let chars: Vec<char> = text.chars().collect();
            if chars.len() == 3 {
                Ok((
                    Value::String(chars[0].to_string()),
                    Value::String(chars[1].to_string()),
                    Value::String(chars[2].to_string()),
                ))
            } else {
                Err(format!(
                    "ValueError: not enough values to unpack (expected 3, got {})",
                    chars.len()
                ))
            }
        }
        Value::Object(map) => {
            if map.len() == 3 {
                let entries: Vec<Value> = map.values().cloned().collect();
                Ok((entries[0].clone(), entries[1].clone(), entries[2].clone()))
            } else {
                Err("KeyError: slice(None, 3, None)".to_string())
            }
        }
        other => Err(format!(
            "TypeError: '{}' object is not subscriptable",
            py_type_name(other)
        )),
    }
}

fn srgb_to_linear(c: f64) -> f64 {
    let val = c / 255.0;
    if val <= 0.03928 {
        val / 12.92
    } else {
        ((val + 0.055) / 1.055).powf(2.4)
    }
}

fn parse_hex_component(part: &str) -> Option<f64> {
    let trimmed = py_strip(part);
    if trimmed.is_empty() {
        return None;
    }
    i64::from_str_radix(trimmed, 16).ok().map(|v| v as f64)
}

fn luminance_from_rgb(r: f64, g: f64, b: f64) -> Result<f64, String> {
    let r_l = srgb_to_linear(r);
    let g_l = srgb_to_linear(g);
    let b_l = srgb_to_linear(b);
    Ok(0.2126 * r_l + 0.7152 * g_l + 0.0722 * b_l)
}

/// Port of `get_relative_luminance` (`src/utils/color_utils.py:194`).
pub fn get_relative_luminance(color_hex_or_rgb: Value) -> Result<f64, String> {
    let (r, g, b) = if let Value::String(ref text) = color_hex_or_rgb {
        let hex_str = py_lstrip_hash(text);
        if hex_str.chars().count() == 6 {
            let chars: Vec<char> = hex_str.chars().collect();
            let parts = [
                chars[0..2].iter().collect::<String>(),
                chars[2..4].iter().collect::<String>(),
                chars[4..6].iter().collect::<String>(),
            ];
            let mut values = [255.0, 255.0, 255.0];
            let mut ok = true;
            for (i, part) in parts.iter().enumerate() {
                if let Some(v) = parse_hex_component(part) {
                    values[i] = v;
                } else {
                    ok = false;
                    break;
                }
            }
            if ok {
                (values[0], values[1], values[2])
            } else {
                (255.0, 255.0, 255.0)
            }
        } else {
            (255.0, 255.0, 255.0)
        }
    } else {
        match py_unpack3(&color_hex_or_rgb) {
            Ok((rv, gv, bv)) => {
                if !py_truthy(&rv) && !matches!(rv, Value::Number(_) | Value::Bool(_)) {
                    return Err(format!(
                        "TypeError: unsupported operand type(s) for /: '{}' and 'float'",
                        py_type_name(&rv)
                    ));
                }
                if !py_truthy(&gv) && !matches!(gv, Value::Number(_) | Value::Bool(_)) {
                    return Err(format!(
                        "TypeError: unsupported operand type(s) for /: '{}' and 'float'",
                        py_type_name(&gv)
                    ));
                }
                if !py_truthy(&bv) && !matches!(bv, Value::Number(_) | Value::Bool(_)) {
                    return Err(format!(
                        "TypeError: unsupported operand type(s) for /: '{}' and 'float'",
                        py_type_name(&bv)
                    ));
                }
                (to_f64(&rv)?, to_f64(&gv)?, to_f64(&bv)?)
            }
            Err(err) => {
                if err.starts_with("TypeError:")
                    && matches!(
                        color_hex_or_rgb,
                        Value::Bool(_) | Value::Number(_) | Value::Null
                    )
                {
                    (255.0, 255.0, 255.0)
                } else {
                    return Err(err);
                }
            }
        }
    };
    luminance_from_rgb(r, g, b)
}

/// Port of `get_contrast_ratio` (`src/utils/color_utils.py:231`).
pub fn get_contrast_ratio(color1: Value, color2: Value) -> Result<f64, String> {
    let l1 = get_relative_luminance(color1)?;
    let l2 = get_relative_luminance(color2)?;
    let (lighter, darker) = if l1 >= l2 { (l1, l2) } else { (l2, l1) };
    Ok((lighter + 0.05) / (darker + 0.05))
}
