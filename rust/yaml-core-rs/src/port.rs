//! The Rust port of `src/utils/yaml/core.py`.
//!
//! Return `Err` where the source throws or raises: the caller gets an error there too.

#![forbid(unsafe_code)]

use regex::Regex;
use serde_json::{Map, Value};
use std::cmp::Ordering;

const LIMB_BASE: u64 = 1_000_000_000;

fn py_isspace(c: char) -> bool {
    c.is_whitespace() || ('\u{1c}'..='\u{1f}').contains(&c)
}

fn py_strip(text: &str) -> &str {
    text.trim_matches(py_isspace)
}

fn tuple_value(items: Vec<Value>) -> Value {
    Value::Object(Map::from_iter([(
        "$tuple".to_string(),
        Value::Array(items),
    )]))
}

fn char_offset(text: &str, byte_offset: usize) -> usize {
    text[..byte_offset].chars().count()
}

fn char_slice(text: &str, start: usize, end: usize) -> String {
    if start >= end {
        return String::new();
    }
    text.chars().skip(start).take(end - start).collect()
}

fn slice_type_error() -> String {
    "TypeError: slice indices must be integers or None or have an __index__ method".to_string()
}

fn big_int_value(digits: &str) -> i128 {
    let text = digits.trim();
    let (negative, body) = match text.strip_prefix('-') {
        Some(rest) => (true, rest),
        None => (false, text.strip_prefix('+').unwrap_or(text)),
    };
    if body.len() > 30 {
        return if negative { i128::MIN } else { i128::MAX };
    }
    match body.parse::<i128>() {
        Ok(value) if negative => -value,
        Ok(value) => value,
        Err(_) => {
            if negative {
                i128::MIN
            } else {
                i128::MAX
            }
        }
    }
}

fn slice_index(value: &Value, len: usize, is_start: bool) -> Result<usize, String> {
    let index: i128 = match value {
        Value::Null => return Ok(if is_start { 0 } else { len }),
        Value::Bool(flag) => i128::from(*flag),
        Value::Number(number) => {
            if let Some(number) = number.as_i64() {
                i128::from(number)
            } else if let Some(number) = number.as_u64() {
                i128::from(number)
            } else {
                return Err(slice_type_error());
            }
        }
        Value::Object(map) if map.len() == 1 && map.contains_key("$int") => {
            big_int_value(map.get("$int").and_then(Value::as_str).unwrap_or("0"))
        }
        _ => return Err(slice_type_error()),
    };
    let len = len as i128;
    let adjusted = if index < 0 { index + len } else { index };
    Ok(adjusted.clamp(0, len) as usize)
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

fn section_bounds(
    content: &str,
    section_name: &str,
) -> Result<Option<(usize, usize, usize)>, String> {
    let pattern = format!(
        r#"(?m)^['"]?{}['"]?[ \t]*:[ \t]*(?:\[[ \t]*\]|\{{[ \t]*\}})?[ \t]*(?:#[^\r\n]*)?\r?$"#,
        regex::escape(section_name)
    );
    let header_pattern = Regex::new(&pattern).map_err(|error| error.to_string())?;
    let Some(matched) = header_pattern.find(content) else {
        return Ok(None);
    };
    let chars: Vec<char> = content.chars().collect();
    let header_start = char_offset(content, matched.start());
    let mut content_start = char_offset(content, matched.end());
    if content_start < chars.len() && chars[content_start] == '\r' {
        content_start += 1;
    }
    if content_start < chars.len() && chars[content_start] == '\n' {
        content_start += 1;
    }
    let after_section: String = chars[content_start..].iter().collect();
    let top_level_pattern =
        Regex::new(r#"(?m)^['"]?[A-Za-z0-9_]+['"]?[ \t]*:"#).map_err(|error| error.to_string())?;
    let section_end = match top_level_pattern.find(&after_section) {
        Some(next) => content_start + char_offset(&after_section, next.start()),
        None => chars.len(),
    };
    let section_end = if section_end <= content_start {
        content_start
    } else {
        section_end
    };
    Ok(Some((header_start, content_start, section_end)))
}

fn bounds_value(bounds: (usize, usize, usize)) -> Value {
    tuple_value(vec![
        Value::from(bounds.0 as u64),
        Value::from(bounds.1 as u64),
        Value::from(bounds.2 as u64),
    ])
}

fn parse_decimal(digits: &str) -> (bool, Vec<u64>) {
    let text = digits.trim();
    let (negative, body) = match text.strip_prefix('-') {
        Some(rest) => (true, rest),
        None => (false, text.strip_prefix('+').unwrap_or(text)),
    };
    let mut limbs: Vec<u64> = vec![0];
    for c in body.chars() {
        let digit = u64::from(c.to_digit(10).unwrap_or(0));
        let mut carry = digit;
        for limb in limbs.iter_mut() {
            let value = *limb * 10 + carry;
            *limb = value % LIMB_BASE;
            carry = value / LIMB_BASE;
        }
        if carry > 0 {
            limbs.push(carry);
        }
    }
    (negative, limbs)
}

fn trim_limbs(limbs: &mut Vec<u64>) {
    while limbs.len() > 1 && limbs.last() == Some(&0) {
        limbs.pop();
    }
}

fn trim_slice(limbs: &[u64]) -> &[u64] {
    let mut len = limbs.len();
    while len > 1 && limbs[len - 1] == 0 {
        len -= 1;
    }
    &limbs[..len]
}

fn limbs_decimal(negative: bool, limbs: &[u64]) -> String {
    let mut iter = limbs.iter().rev();
    let mut out = iter.next().copied().unwrap_or(0).to_string();
    for limb in iter {
        out.push_str(&format!("{limb:09}"));
    }
    if negative && out != "0" {
        out.insert(0, '-');
    }
    out
}

fn add_limbs(a: &[u64], b: &[u64]) -> Vec<u64> {
    let mut out = Vec::with_capacity(a.len().max(b.len()) + 1);
    let mut carry = 0u64;
    for index in 0..a.len().max(b.len()) {
        let sum = a.get(index).copied().unwrap_or(0) + b.get(index).copied().unwrap_or(0) + carry;
        out.push(sum % LIMB_BASE);
        carry = sum / LIMB_BASE;
    }
    if carry > 0 {
        out.push(carry);
    }
    trim_limbs(&mut out);
    out
}

fn sub_limbs(a: &[u64], b: &[u64]) -> Vec<u64> {
    let mut out = a.to_vec();
    let mut borrow = 0u64;
    for (index, limb) in out.iter_mut().enumerate() {
        let rhs = b.get(index).copied().unwrap_or(0) + borrow;
        if *limb >= rhs {
            *limb -= rhs;
            borrow = 0;
        } else {
            *limb = *limb + LIMB_BASE - rhs;
            borrow = 1;
        }
    }
    trim_limbs(&mut out);
    out
}

fn compare_limbs(a: &[u64], b: &[u64]) -> Ordering {
    let a = trim_slice(a);
    let b = trim_slice(b);
    a.len()
        .cmp(&b.len())
        .then_with(|| a.iter().rev().cmp(b.iter().rev()))
}

fn add_decimal(digits: &str, delta: u64) -> String {
    let (negative, limbs) = parse_decimal(digits);
    let mut delta_limbs = vec![delta % LIMB_BASE, delta / LIMB_BASE];
    trim_limbs(&mut delta_limbs);
    if !negative {
        return limbs_decimal(false, &add_limbs(&limbs, &delta_limbs));
    }
    match compare_limbs(&limbs, &delta_limbs) {
        Ordering::Less => limbs_decimal(false, &sub_limbs(&delta_limbs, &limbs)),
        _ => limbs_decimal(true, &sub_limbs(&limbs, &delta_limbs)),
    }
}

fn int_from_i128(value: i128) -> Value {
    match i64::try_from(value) {
        Ok(small) => Value::from(small),
        Err(_) => Value::Object(Map::from_iter([(
            "$int".to_string(),
            Value::String(value.to_string()),
        )])),
    }
}

fn int_from_decimal(text: &str) -> Value {
    match text.parse::<i64>() {
        Ok(small) => Value::from(small),
        Err(_) => Value::Object(Map::from_iter([(
            "$int".to_string(),
            Value::String(text.to_string()),
        )])),
    }
}

fn add_int(value: &Value, delta: u64) -> Result<Value, String> {
    let delta_i = i128::from(delta);
    match value {
        Value::Bool(flag) => Ok(int_from_i128(i128::from(*flag) + delta_i)),
        Value::Number(number) => {
            if let Some(number) = number.as_i64() {
                Ok(int_from_i128(i128::from(number) + delta_i))
            } else if let Some(number) = number.as_u64() {
                Ok(int_from_i128(i128::from(number) + delta_i))
            } else {
                Err("TypeError: unsupported operand type(s) for +: 'float' and 'int'".to_string())
            }
        }
        Value::Object(map) if map.len() == 1 && map.contains_key("$int") => {
            let digits = map.get("$int").and_then(Value::as_str).unwrap_or("0");
            Ok(int_from_decimal(&add_decimal(digits, delta)))
        }
        _ => Err(format!(
            "TypeError: unsupported operand type(s) for +: '{}' and 'int'",
            py_type_name(value)
        )),
    }
}

fn is_line_break(c: char) -> bool {
    matches!(
        c,
        '\n' | '\r'
            | '\u{0b}'
            | '\u{0c}'
            | '\u{1c}'
            | '\u{1d}'
            | '\u{1e}'
            | '\u{85}'
            | '\u{2028}'
            | '\u{2029}'
    )
}

fn split_lines_keep_ends(text: &str) -> Vec<String> {
    let chars: Vec<char> = text.chars().collect();
    let mut lines = Vec::new();
    let mut start = 0;
    let mut index = 0;
    while index < chars.len() {
        if chars[index] == '\r' && index + 1 < chars.len() && chars[index + 1] == '\n' {
            index += 2;
            lines.push(chars[start..index].iter().collect());
            start = index;
        } else if is_line_break(chars[index]) {
            index += 1;
            lines.push(chars[start..index].iter().collect());
            start = index;
        } else {
            index += 1;
        }
    }
    if start < chars.len() {
        lines.push(chars[start..].iter().collect());
    }
    lines
}

fn fixed_list_item(line: &str) -> Option<String> {
    let chars: Vec<char> = line.chars().collect();
    let len = chars.len();
    let mut dash = 0;
    while dash < len && (chars[dash] == ' ' || chars[dash] == '\t') {
        dash += 1;
    }
    if dash >= len || chars[dash] != '-' {
        return None;
    }
    let mut mid = dash + 1;
    while mid < len && (chars[mid] == ' ' || chars[mid] == '\t') {
        mid += 1;
    }
    for k in (dash + 1..=mid).rev() {
        if k >= len || matches!(chars[k], '\r' | '\n' | '#') {
            continue;
        }
        let mut m = k + 1;
        loop {
            let mut q = m;
            while q < len && (chars[q] == ' ' || chars[q] == '\t') {
                q += 1;
            }
            if q == len || chars[q] == '#' {
                let mut out = String::from("  - ");
                out.extend(&chars[k..m]);
                out.extend(&chars[m..]);
                return Some(out);
            }
            if m >= len || matches!(chars[m], '\r' | '\n' | '#') {
                break;
            }
            m += 1;
        }
    }
    None
}

fn fix_additional_apps_items(section: &str) -> String {
    let mut out = String::with_capacity(section.len());
    for segment in section.split_inclusive('\n') {
        match segment.strip_suffix('\n') {
            Some(line) => {
                match fixed_list_item(line) {
                    Some(fixed) => out.push_str(&fixed),
                    None => out.push_str(line),
                }
                out.push('\n');
            }
            None => match fixed_list_item(segment) {
                Some(fixed) => out.push_str(&fixed),
                None => out.push_str(segment),
            },
        }
    }
    out
}

/// Port of `_newline_style` (`src/utils/yaml/core.py:158`).
pub fn _newline_style(content: String) -> Result<String, String> {
    Ok(if content.contains("\r\n") {
        "\r\n".to_string()
    } else {
        "\n".to_string()
    })
}

/// Port of `_get_section_bounds` (`src/utils/yaml/core.py:381`).
pub fn _get_section_bounds(
    content: String,
    section_name: String,
) -> Result<Option<serde_json::Value>, String> {
    Ok(section_bounds(&content, &section_name)?.map(bounds_value))
}

/// Port of `_expand_flow_section_if_needed` (`src/utils/yaml/core.py:420`).
pub fn _expand_flow_section_if_needed(
    content: String,
    section_name: String,
    bounds: serde_json::Value,
) -> Result<serde_json::Value, String> {
    let (h_start_value, c_start_value, _) = unpack3(&bounds)?;
    let chars: Vec<char> = content.chars().collect();
    let h_start = slice_index(&h_start_value, chars.len(), true)?;
    let c_start = slice_index(&c_start_value, chars.len(), false)?;
    let header_line = char_slice(&content, h_start, c_start);
    let pattern = format!(
        r#"^([ \t]*{}[ \t]*:)[ \t]*(?:\[[ \t]*\]|\{{[ \t]*\}})([ \t]*(?:#[^\r\n]*)?[\r\n]*)$"#,
        regex::escape(&section_name)
    );
    let flow_pattern = Regex::new(&pattern).map_err(|error| error.to_string())?;
    if let Some(caps) = flow_pattern.captures(&header_line) {
        let new_header = format!(
            "{}{}",
            caps.get(1).map_or("", |m| m.as_str()),
            caps.get(2).map_or("", |m| m.as_str())
        );
        let mut new_content: String = chars[..h_start].iter().collect();
        new_content.push_str(&new_header);
        new_content.extend(&chars[c_start..]);
        if let Some(new_bounds) = section_bounds(&new_content, &section_name)? {
            return Ok(tuple_value(vec![
                Value::String(new_content),
                bounds_value(new_bounds),
            ]));
        }
        return Ok(tuple_value(vec![Value::String(new_content), bounds]));
    }
    Ok(tuple_value(vec![Value::String(content), bounds]))
}

/// Port of `_find_section_insert_pos` (`src/utils/yaml/core.py:438`).
pub fn _find_section_insert_pos(
    content: String,
    bounds: serde_json::Value,
) -> Result<serde_json::Value, String> {
    let (_, content_start_value, section_end_value) = unpack3(&bounds)?;
    let chars: Vec<char> = content.chars().collect();
    let start = slice_index(&content_start_value, chars.len(), true)?;
    let end = slice_index(&section_end_value, chars.len(), false)?;
    let section_text = char_slice(&content, start, end);
    let mut last_item_end = 0usize;
    let mut curr_offset = 0usize;
    for line in split_lines_keep_ends(&section_text) {
        let stripped = py_strip(&line);
        let indented = line.starts_with(' ') || line.starts_with('\t');
        if !stripped.is_empty() && !stripped.starts_with('#') {
            if indented {
                last_item_end = curr_offset + line.chars().count();
            } else {
                break;
            }
        }
        curr_offset += line.chars().count();
    }
    if last_item_end > 0 {
        return add_int(&content_start_value, last_item_end as u64);
    }
    Ok(content_start_value)
}

/// Port of `_fix_additional_apps_indentation` (`src/utils/yaml/core.py:702`).
pub fn _fix_additional_apps_indentation(content: String) -> Result<serde_json::Value, String> {
    let Some((_, content_start, section_end)) = section_bounds(&content, "AdditionalApps")? else {
        return Ok(tuple_value(vec![
            Value::String(content),
            Value::Bool(false),
        ]));
    };
    let chars: Vec<char> = content.chars().collect();
    let section_content: String = chars[content_start..section_end].iter().collect();
    let fixed_section = fix_additional_apps_items(&section_content);
    if fixed_section != section_content {
        let mut fixed_content: String = chars[..content_start].iter().collect();
        fixed_content.push_str(&fixed_section);
        fixed_content.extend(&chars[section_end..]);
        return Ok(tuple_value(vec![
            Value::String(fixed_content),
            Value::Bool(true),
        ]));
    }
    Ok(tuple_value(vec![
        Value::String(content),
        Value::Bool(false),
    ]))
}
