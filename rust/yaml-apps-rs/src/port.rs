//! The Rust port of `src/utils/yaml/apps.py`.
//!
//! Return `Err` where the source throws or raises: the caller gets an error there too.

#![forbid(unsafe_code)]

use serde_json::Value;

fn py_isspace(c: char) -> bool {
    c.is_whitespace() || ('\x1c'..='\x1f').contains(&c)
}

fn py_strip(text: &str) -> &str {
    text.trim_matches(py_isspace)
}

fn py_type_name(value: &Value) -> &'static str {
    match value {
        Value::Null => "NoneType",
        Value::Bool(_) => "bool",
        Value::Number(number) if number.is_f64() => "float",
        Value::Number(_) => "int",
        Value::String(_) => "str",
        Value::Array(_) => "list",
        Value::Object(map) => {
            if map.len() == 1 {
                match map.keys().next().map(String::as_str) {
                    Some("$int") => "int",
                    Some("$float" | "$num") => "float",
                    Some("$tuple") => "tuple",
                    Some("$set") => "set",
                    Some("$dict") => "dict",
                    Some("$undefined") => "NoneType",
                    Some("$bytes") => "bytes",
                    Some("$path") => "PosixPath",
                    _ => "dict",
                }
            } else {
                "dict"
            }
        }
    }
}

fn unpack_error(value: &Value) -> String {
    format!(
        "TypeError: cannot unpack non-iterable {} object",
        py_type_name(value)
    )
}

fn unpack_items(bounds: &Value) -> Result<Vec<Value>, String> {
    match bounds {
        Value::Array(items) => Ok(items.clone()),
        Value::String(text) => Ok(text.chars().map(|c| Value::String(c.to_string())).collect()),
        Value::Object(map) => {
            if map.len() == 1 {
                if let Some(inner) = map.get("$object").and_then(Value::as_object) {
                    return Ok(inner.keys().map(|key| Value::String(key.clone())).collect());
                }
                let Some((key, inner)) = map.iter().next() else {
                    return Ok(Vec::new());
                };
                match key.as_str() {
                    "$tuple" | "$set" => Ok(inner.as_array().cloned().unwrap_or_default()),
                    "$dict" => Ok(inner
                        .as_array()
                        .map(|pairs| {
                            pairs
                                .iter()
                                .filter_map(|pair| {
                                    pair.as_array().and_then(|pair| pair.first()).cloned()
                                })
                                .collect()
                        })
                        .unwrap_or_default()),
                    "$bytes" => Ok(inner
                        .as_array()
                        .map(|bytes| {
                            bytes
                                .iter()
                                .filter_map(|byte| byte.as_u64().map(Value::from))
                                .collect()
                        })
                        .unwrap_or_default()),
                    "$int" | "$float" | "$num" | "$undefined" | "$path" | "$range" | "$cycle"
                    | "$repr" | "$date" | "$datetime" | "$time" | "$timedelta" | "$decimal"
                    | "$fraction" | "$complex" | "$uuid" | "$numpy" | "$utf16" | "$codepoints"
                    | "$object" => Err(unpack_error(bounds)),
                    _ => Ok(map.keys().map(|key| Value::String(key.clone())).collect()),
                }
            } else {
                Ok(map.keys().map(|key| Value::String(key.clone())).collect())
            }
        }
        _ => Err(unpack_error(bounds)),
    }
}

fn unpack3(bounds: &Value) -> Result<(Value, Value, Value), String> {
    let items = unpack_items(bounds)?;
    match items.as_slice() {
        [first, second, third] => Ok((first.clone(), second.clone(), third.clone())),
        _ if items.len() > 3 => {
            Err("ValueError: too many values to unpack (expected 3)".to_string())
        }
        _ => Err(format!(
            "ValueError: not enough values to unpack (expected 3, got {})",
            items.len()
        )),
    }
}

fn index_value(value: &Value) -> Result<i128, String> {
    match value {
        Value::Bool(b) => Ok(i128::from(*b)),
        Value::Number(number) => number.as_i64().map(i128::from).ok_or_else(|| {
            format!(
                "TypeError: '{}' object cannot be interpreted as an integer",
                py_type_name(value)
            )
        }),
        Value::Object(map) if map.len() == 1 && map.contains_key("$int") => map
            .get("$int")
            .and_then(Value::as_str)
            .and_then(|text| text.trim().parse::<i128>().ok())
            .ok_or_else(|| {
                format!(
                    "TypeError: '{}' object cannot be interpreted as an integer",
                    py_type_name(value)
                )
            }),
        _ => Err(format!(
            "TypeError: '{}' object cannot be interpreted as an integer",
            py_type_name(value)
        )),
    }
}

fn slice_char_start(index: i128, len: usize) -> usize {
    let len_i = len as i128;
    if index < 0 {
        (len_i + index).max(0) as usize
    } else {
        index.min(len_i) as usize
    }
}

// Python `str.splitlines(keepends=True)`.
fn split_lines_keepends(chars: &[char]) -> Vec<(usize, usize)> {
    let mut lines = Vec::new();
    let mut start = 0;
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        let is_break = matches!(
            c,
            '\n' | '\r'
                | '\x0b'
                | '\x0c'
                | '\x1c'
                | '\x1d'
                | '\x1e'
                | '\u{85}'
                | '\u{2028}'
                | '\u{2029}'
        );
        if is_break {
            let end = if c == '\r' && i + 1 < chars.len() && chars[i + 1] == '\n' {
                i + 2
            } else {
                i + 1
            };
            lines.push((start, end));
            i = end;
            start = end;
        } else {
            i += 1;
        }
    }
    if start < chars.len() {
        lines.push((start, chars.len()));
    }
    lines
}

/// Port of `_append_to_additional_apps` (`src/utils/yaml/apps.py:51`).
pub fn _append_to_additional_apps(
    content: String,
    app_id: String,
    comment: String,
    bounds: Value,
) -> Result<String, String> {
    let (_, content_start_value, section_end_value) = unpack3(&bounds)?;
    let chars: Vec<char> = content.chars().collect();
    let content_start = slice_char_start(index_value(&content_start_value)?, chars.len());
    let section_end = slice_char_start(index_value(&section_end_value)?, chars.len());
    let sec_end = section_end.max(content_start);
    let sec_chars = &chars[content_start..sec_end];

    let mut last_item_end_offset: usize = 0;
    let mut curr_offset: usize = 0;
    for (start, end) in split_lines_keepends(sec_chars) {
        let line: String = sec_chars[start..end].iter().collect();
        let stripped = py_strip(&line);
        let line_len = end - start;
        if stripped.starts_with('-') {
            last_item_end_offset = curr_offset + line_len;
        } else if !stripped.is_empty()
            && !stripped.starts_with('#')
            && !line.starts_with(' ')
            && !line.starts_with('\t')
        {
            break;
        }
        curr_offset += line_len;
    }

    let entry_line = if comment.is_empty() {
        format!("  - {app_id}\n")
    } else {
        format!("  - {app_id} # {comment}\n")
    };
    let insert_pos = if last_item_end_offset > 0 {
        content_start + last_item_end_offset
    } else {
        content_start
    };
    let insert_pos = insert_pos.min(chars.len());
    let mut out: String = chars[..insert_pos].iter().collect();
    out.push_str(&entry_line);
    out.extend(&chars[insert_pos..]);
    Ok(out)
}
