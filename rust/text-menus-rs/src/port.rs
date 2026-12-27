//! The Rust port of `src/ui/text_menus.py` (pure sorting/formatting helpers).
//!
//! Return `Err` where the source throws or raises: the caller gets an error there too.

#![forbid(unsafe_code)]

use std::collections::HashSet;

use serde_json::{Map, Value};

fn tuple_value(items: Vec<Value>) -> Value {
    Value::Object(Map::from_iter([(
        "$tuple".to_string(),
        Value::Array(items),
    )]))
}

fn map_of(value: &Value) -> Option<&Map<String, Value>> {
    match value {
        Value::Object(map) => Some(map),
        _ => None,
    }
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
                if map.contains_key("$undefined") {
                    return false;
                }
                if let Some(inner) = map.get("$num").and_then(Value::as_str) {
                    return inner != "-0";
                }
                if let Some(inner) = map.get("$int").and_then(Value::as_str) {
                    return inner.chars().any(|c| !matches!(c, '0' | '-' | '+'));
                }
                if let Some(Value::Array(items)) = map.get("$set").or_else(|| map.get("$tuple")) {
                    return !items.is_empty();
                }
                if let Some(Value::Object(inner)) = map.get("$object") {
                    return !inner.is_empty();
                }
                if let Some(Value::Array(pairs)) = map.get("$dict") {
                    return !pairs.is_empty();
                }
                if let Some(Value::Array(items)) = map.get("$bytes") {
                    return !items.is_empty();
                }
            }
            !map.is_empty()
        }
    }
}

fn py_str(value: &Value) -> String {
    match value {
        Value::Null => "None".to_string(),
        Value::Bool(true) => "True".to_string(),
        Value::Bool(false) => "False".to_string(),
        Value::Number(number) => number.to_string(),
        Value::String(text) => text.clone(),
        Value::Array(items) => {
            let inner: Vec<String> = items.iter().map(py_repr).collect();
            format!("[{}]", inner.join(", "))
        }
        Value::Object(map) => {
            if map.len() == 1 {
                if let Some(inner) = map.get("$int").and_then(Value::as_str) {
                    return inner.to_string();
                }
                if let Some(inner) = map.get("$float").and_then(Value::as_str) {
                    return inner.to_string();
                }
                if let Some(inner) = map.get("$num").and_then(Value::as_str) {
                    return inner.to_string();
                }
                if let Some(inner) = map.get("$path") {
                    return match inner {
                        Value::String(text) => text.clone(),
                        other => py_str(other),
                    };
                }
                if let Some(items) = map
                    .get("$tuple")
                    .or_else(|| map.get("$set"))
                    .and_then(Value::as_array)
                {
                    let inner: Vec<String> = items.iter().map(py_repr).collect();
                    return format!("({})", inner.join(", "));
                }
            }
            py_repr(value)
        }
    }
}

fn py_repr(value: &Value) -> String {
    match value {
        Value::Null => "None".to_string(),
        Value::Bool(true) => "True".to_string(),
        Value::Bool(false) => "False".to_string(),
        Value::Number(number) => number.to_string(),
        Value::String(text) => py_repr_str(text),
        Value::Array(items) => {
            let inner: Vec<String> = items.iter().map(py_repr).collect();
            format!("[{}]", inner.join(", "))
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
            let pairs: Vec<String> = map
                .iter()
                .map(|(key, item)| format!("{}: {}", py_repr_str(key), py_repr(item)))
                .collect();
            format!("{{{}}}", pairs.join(", "))
        }
    }
}

fn py_repr_str(text: &str) -> String {
    let quote = if text.contains('\'') && !text.contains('"') {
        '"'
    } else {
        '\''
    };
    let mut out = String::new();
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

fn py_lower(text: &str) -> String {
    text.to_lowercase()
}

/// `str(value).lower()` for non-None values.
fn str_lower(value: &Value) -> String {
    py_lower(&py_str(value))
}

fn py_int(size: &Value) -> Result<i64, String> {
    match size {
        Value::Bool(true) => Ok(1),
        Value::Bool(false) => Ok(0),
        Value::Number(number) => number
            .as_i64()
            .or_else(|| number.as_f64().map(|f| f as i64))
            .ok_or_else(|| "TypeError: int() argument must be a string or a number".to_string()),
        Value::String(text) => {
            let trimmed = text.trim();
            trimmed.parse::<i64>().map_err(|_| {
                format!(
                    "ValueError: invalid literal for int() with base 10: {}",
                    py_repr_str(text)
                )
            })
        }
        other => Err(format!(
            "TypeError: int() argument must be a string, a bytes-like object or a real number, not '{}'",
            type_name(other)
        )),
    }
}

fn type_name(value: &Value) -> &'static str {
    match value {
        Value::Null => "NoneType",
        Value::Bool(_) => "bool",
        Value::Number(number) if number.is_f64() => "float",
        Value::Number(_) => "int",
        Value::String(_) => "str",
        Value::Array(_) => "list",
        Value::Object(map) => match map.keys().next().map(String::as_str) {
            Some("$tuple") | Some("$set") if map.len() == 1 => {
                if map.contains_key("$tuple") {
                    "tuple"
                } else {
                    "set"
                }
            }
            Some("$int" | "$float" | "$num") if map.len() == 1 => "int",
            Some("$path") if map.len() == 1 => "PosixPath",
            Some("$object") if map.len() == 1 => "dict",
            _ => "dict",
        },
    }
}

/// Python `f"{size_gb:.2f}"` for a positive value.
fn format_gb(size_bytes: i64) -> String {
    let size_gb = size_bytes as f64 / (1024f64 * 1024f64 * 1024f64);
    let rounded = format!("{size_gb:.2}");
    // Python rounds half to even on the exact binary value; Rust's `{:.2}` matches.
    rounded
}

/// Port of `_calculate_os_priority` (`src/ui/text_menus.py:28`).
pub fn _calculate_os_priority(os_val: Option<String>) -> Result<i64, String> {
    let Some(os_val) = os_val else {
        return Ok(4);
    };
    let os_str = py_lower(&os_val);
    if os_str == "windows" {
        return Ok(1);
    }
    if os_str == "linux" {
        return Ok(2);
    }
    if os_str.contains("all") {
        return Ok(3);
    }
    if os_str == "macosx" || os_str == "macos" {
        return Ok(5);
    }
    Ok(4)
}

/// Port of `_calculate_lang_priority` (`src/ui/text_menus.py:44`).
pub fn _calculate_lang_priority(
    lang_val: Option<String>,
    desc_str: String,
) -> Result<Value, String> {
    let is_no_language =
        lang_val.is_none() && !desc_str.contains("english") && !desc_str.contains("japanese");
    let second = |fallback: &str| {
        lang_val
            .as_ref()
            .filter(|l| !l.is_empty())
            .map(|l| py_lower(l))
            .unwrap_or_else(|| fallback.to_string())
    };
    let (priority, key) = if desc_str.contains("english") {
        (1, second("english"))
    } else if is_no_language {
        (1, "english".to_string())
    } else if desc_str.contains("japanese") {
        (2, "japanese".to_string())
    } else {
        (3, second("zzzz"))
    };
    Ok(tuple_value(vec![
        Value::Number(priority.into()),
        Value::String(key),
    ]))
}

/// Port of `_sort_depots` (`src/ui/text_menus.py:62`).
pub fn _sort_depots(depots_map: Value) -> Result<Vec<Value>, String> {
    let Value::Object(map) = depots_map else {
        return Err("AttributeError: object has no attribute 'items'".to_string());
    };
    let items: Vec<(String, Value)> = map.into_iter().collect();
    let mut keys: Vec<(i64, i64, String, String)> = Vec::with_capacity(items.len());
    for (depot_id, depot_data) in &items {
        let Some(data) = map_of(depot_data) else {
            return Err(format!(
                "AttributeError: '{}' object has no attribute 'get'",
                type_name(depot_data)
            ));
        };
        let os_value = data.get("oslist");
        let os_priority = _calculate_os_priority(os_value.filter(|v| !v.is_null()).map(py_str))?;
        let desc_value = data
            .get("desc")
            .cloned()
            .unwrap_or(Value::String(String::new()));
        let desc_str = str_lower(&desc_value);
        let lang_val = data.get("language").filter(|v| !v.is_null()).map(py_str);
        let r = _calculate_lang_priority(lang_val, desc_str)?;
        let t = &r["$tuple"];
        keys.push((
            os_priority,
            t[0].as_i64().unwrap_or(0),
            t[1].as_str().unwrap_or("").to_string(),
            depot_id.clone(),
        ));
    }
    let mut order: Vec<usize> = (0..items.len()).collect();
    order.sort_by(|&a, &b| keys[a].cmp(&keys[b]));
    Ok(order
        .into_iter()
        .map(|index| {
            let (depot_id, depot_data) = &items[index];
            tuple_value(vec![Value::String(depot_id.clone()), depot_data.clone()])
        })
        .collect())
}

/// Port of `_format_size` (`src/ui/text_menus.py:76`).
pub fn _format_size(size: Value) -> Result<String, String> {
    if !py_truthy(&size) {
        return Ok("-".to_string());
    }
    let Ok(size_bytes) = py_int(&size) else {
        return Ok("-".to_string());
    };
    if size_bytes > 0 {
        return Ok(format!("{} GB", format_gb(size_bytes)));
    }
    Ok("-".to_string())
}

/// Port of `_format_os` (`src/ui/text_menus.py:90`).
pub fn _format_os(os_val: Option<String>) -> Result<String, String> {
    let Some(os_val) = os_val else {
        return Ok("[dim]All[/dim]".to_string());
    };
    if os_val.is_empty() {
        return Ok("[dim]All[/dim]".to_string());
    }
    let os_lower = py_lower(&os_val);
    if os_lower == "windows" {
        return Ok("[cyan]Windows[/cyan]".to_string());
    }
    if os_lower == "linux" {
        return Ok("[green]Linux[/green]".to_string());
    }
    if os_lower.contains("all") {
        return Ok("[yellow]All[/yellow]".to_string());
    }
    if os_lower.contains("mac") {
        return Ok("[magenta]macOS[/magenta]".to_string());
    }
    Ok(format!("[dim]{os_val}[/dim]"))
}

const DECIMAL_BLOCKS: &[u32] = &[
    48, 1632, 1776, 1984, 2406, 2534, 2662, 2790, 2918, 3046, 3174, 3302, 3430, 3558, 3664, 3792,
    3872, 4160, 4240, 6112, 6160, 6470, 6608, 6784, 6800, 6992, 7088, 7232, 7248, 42528, 43216,
    43264, 43472, 43504, 43600, 44016, 65296, 66720, 68912, 69734, 69872, 69942, 70096, 70384,
    70736, 70864, 71248, 71360, 71472, 71904, 72016, 72784, 73040, 73120, 73552, 92768, 92864,
    93008, 120782, 120792, 120802, 120812, 120822, 123200, 123632, 124144, 125264, 130032,
];

fn decimal_value(c: char) -> Option<u32> {
    let cp = c as u32;
    DECIMAL_BLOCKS
        .iter()
        .find(|&&start| (start..start + 10).contains(&cp))
        .map(|&start| cp - start)
}

fn py_isdigit_str(text: &str) -> bool {
    !text.is_empty() && text.chars().all(|c| decimal_value(c).is_some())
}

fn py_isspace(c: char) -> bool {
    c.is_whitespace() || ('\x1c'..='\x1f').contains(&c)
}

fn py_strip(text: &str) -> &str {
    text.trim_matches(py_isspace)
}

fn parse_int_token(token: &str) -> Result<i64, String> {
    let mut value: i128 = 0;
    for c in token.chars() {
        let d = decimal_value(c).ok_or_else(|| {
            format!(
                "ValueError: invalid literal for int() with base 10: {}",
                py_repr_str(token)
            )
        })?;
        value = value.saturating_mul(10).saturating_add(d as i128);
    }
    Ok(value.clamp(i64::MIN as i128, i64::MAX as i128) as i64)
}

fn big_int(value: &Value) -> Option<i64> {
    match value {
        Value::Bool(true) => Some(1),
        Value::Bool(false) => Some(0),
        Value::Number(n) => n.as_i64().or_else(|| n.as_f64().map(|f| f as i64)),
        Value::String(text) => parse_int_token(py_strip(text)).ok(),
        Value::Object(map) if map.len() == 1 => map
            .get("$int")
            .and_then(Value::as_str)
            .map(|text| parse_int_token(py_strip(text)).unwrap_or(0)),
        _ => None,
    }
}

/// `list(range(max_count))`, refusing sizes whose allocation Python cannot satisfy.
fn range_indices(max_count: i64) -> Result<Vec<i64>, String> {
    if max_count > 100_000_000 {
        return Err("MemoryError: ".to_string());
    }
    Ok((0..max_count.max(0)).collect())
}

/// Port of `_parse_numeric_selection` (`src/ui/text_menus.py:106`).
///
/// `default_all` defaults to `True` in the source.
///
/// `default_indices` defaults to `None` in the source.
pub fn _parse_numeric_selection(
    user_input: String,
    max_count: Value,
    default_all: bool,
    default_indices: Option<Vec<i64>>,
) -> Result<Option<Vec<i64>>, String> {
    let max_count = big_int(&max_count).unwrap_or(0);
    let text = py_lower(py_strip(&user_input));
    if matches!(text.as_str(), "q" | "quit" | "exit" | "cancel") {
        return Ok(None);
    }
    if text.is_empty() {
        if let Some(indices) = default_indices {
            return Ok(Some(indices));
        }
        return Ok(Some(if default_all {
            range_indices(max_count)?
        } else {
            Vec::new()
        }));
    }
    if matches!(text.as_str(), "all" | "a" | "*") {
        return Ok(Some(range_indices(max_count)?));
    }
    if matches!(text.as_str(), "none" | "n" | "d" | "0") {
        return Ok(Some(Vec::new()));
    }
    if matches!(text.as_str(), "smart" | "auto" | "rec" | "recommended")
        && default_indices.is_some()
    {
        return Ok(Some(default_indices.unwrap_or_default()));
    }
    let mut selected: HashSet<i64> = HashSet::new();
    let replaced = text.replace(',', " ");
    let tokens: Vec<&str> = replaced
        .split_whitespace()
        .filter(|t| !t.is_empty())
        .collect();
    let out_of_range = |idx: i64| format!("Number {idx} is out of range (1-{max_count})");
    for token in tokens {
        if token.contains('-') {
            let (first, second) = token.split_once('-').unwrap_or((token, ""));
            if py_isdigit_str(first) && py_isdigit_str(second) {
                let (mut start, mut end) = (parse_int_token(first)?, parse_int_token(second)?);
                if start > end {
                    std::mem::swap(&mut start, &mut end);
                }
                for idx in start..=end {
                    if (1..=max_count).contains(&idx) {
                        selected.insert(idx - 1);
                    } else {
                        return Err(out_of_range(idx));
                    }
                }
            } else {
                return Err(format!("Invalid range '{token}'"));
            }
        } else if py_isdigit_str(token) {
            let idx = parse_int_token(token)?;
            if (1..=max_count).contains(&idx) {
                selected.insert(idx - 1);
            } else {
                return Err(out_of_range(idx));
            }
        } else {
            return Err(format!("Unrecognized option '{token}'"));
        }
    }
    let mut list: Vec<i64> = selected.into_iter().collect();
    list.sort_unstable();
    Ok(Some(list))
}
