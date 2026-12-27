//! The Rust port of `src/utils/dlc_helpers.py` (pure depot classification helpers).
//!
//! Return `Err` where the source throws or raises: the caller gets an error there too.

#![forbid(unsafe_code)]

use regex::Regex;
use serde_json::{Map, Value};
use std::sync::OnceLock;

fn re(pattern: &str) -> Regex {
    // INFALLIBLE: fixed pattern with no user input.
    Regex::new(pattern).expect("fixed regex")
}

fn base_depot_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| re(r"(?i)^(?:\[(?:WINDOWS|LINUX|MACOS|OSX|ALL)\]\s*)?Depot\s*\d+$"))
}

fn dlc_num_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| re(r"(?i)\bdlc\s+\d+"))
}

fn py_isspace(c: char) -> bool {
    c.is_whitespace() || ('\u{1c}'..='\u{1f}').contains(&c)
}

fn py_strip(text: &str) -> &str {
    text.trim_matches(py_isspace)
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

fn is_int_digits(text: &str) -> bool {
    !text.is_empty() && text.chars().all(|c| c.is_ascii_digit())
}

fn py_str(value: &Value) -> String {
    match value {
        Value::Null => "None".to_string(),
        Value::Bool(true) => "True".to_string(),
        Value::Bool(false) => "False".to_string(),
        Value::Number(n) => n.to_string(),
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
            if let Some(inner) = map.get("$undefined").and_then(Value::as_bool) {
                let _ = inner;
                return "None".to_string();
            }
            let parts: Vec<String> = map
                .iter()
                .map(|(k, v)| format!("'{}': {}", k, py_repr(v)))
                .collect();
            format!("{{{}}}", parts.join(", "))
        }
    }
}

fn py_repr(value: &Value) -> String {
    match value {
        Value::String(s) => format!("'{s}'"),
        other => py_str(other),
    }
}

fn is_undefined_marker(value: &Value) -> bool {
    matches!(value, Value::Object(map) if map.len() == 1 && map.contains_key("$undefined"))
}

fn is_marker_object(map: &Map<String, Value>) -> bool {
    if map.len() != 1 {
        return false;
    }
    let key = map.keys().next().map_or("", |k| k.as_str());
    matches!(
        key,
        "$undefined" | "$int" | "$float" | "$num" | "$tuple" | "$bytes" | "$path" | "$utf16"
    )
}

fn iter_values(value: &Value) -> Result<Vec<Value>, String> {
    match value {
        Value::Array(items) => Ok(items.clone()),
        Value::String(text) => Ok(text.chars().map(|c| Value::String(c.to_string())).collect()),
        Value::Object(map) => {
            if is_marker_object(map) {
                if map.contains_key("$undefined") {
                    return Ok(Vec::new());
                }
                return Err(format!(
                    "TypeError: '{}' object is not iterable",
                    py_type_name(value)
                ));
            }
            Ok(map.values().cloned().collect())
        }
        other => Err(format!(
            "TypeError: '{}' object is not iterable",
            py_type_name(other)
        )),
    }
}

fn iter_keys(value: &Value) -> Result<Vec<Value>, String> {
    match value {
        Value::Object(map) => {
            if is_marker_object(map) {
                if map.contains_key("$undefined") {
                    return Ok(Vec::new());
                }
                return Err(format!(
                    "TypeError: '{}' object is not iterable",
                    py_type_name(value)
                ));
            }
            Ok(map.keys().map(|k| Value::String(k.clone())).collect())
        }
        other => iter_values(other),
    }
}

fn meta_get<'a>(meta: &'a Value, key: &str) -> Result<Option<&'a Value>, String> {
    match meta {
        Value::Object(map) => {
            if is_undefined_marker(meta) {
                return Err("AttributeError: 'function' object has no attribute 'get'".to_string());
            }
            Ok(map.get(key))
        }
        other => Err(format!(
            "AttributeError: '{}' object has no attribute 'get'",
            py_type_name(other)
        )),
    }
}

fn meta_truthy(value: Option<&Value>) -> bool {
    value.is_some_and(py_truthy)
}

fn meta_str(value: Option<&Value>) -> String {
    match value {
        None => String::new(),
        Some(v) => py_str(v),
    }
}

fn dlc_set_from(dlc_appids: Option<&Value>) -> Result<Vec<String>, String> {
    let Some(value) = dlc_appids else {
        return Ok(Vec::new());
    };
    if !py_truthy(value) {
        // `dlc_appids or []`: falsy values become [].
        // Truthiness of {} / 0 / "" is handled by the real check below.
    }
    let iterable = if py_truthy(value) {
        value
    } else {
        return Ok(Vec::new());
    };
    let items = iter_values(iterable)?;
    let mut out = Vec::new();
    for item in items {
        let text = py_strip(&py_str(&item)).to_string();
        if is_int_digits(&text) {
            out.push(text);
        }
    }
    Ok(out)
}

fn base_appid_str(base_appid: Option<&Value>) -> Result<String, String> {
    match base_appid {
        None => Ok(String::new()),
        Some(v) if !py_truthy(v) => Ok(String::new()),
        Some(v) => Ok(py_strip(&py_str(v)).to_string()),
    }
}

fn is_dlc_depot_core(
    depot_id_str: &str,
    desc: &str,
    base_appid_str: &str,
    depot_meta: Option<&Value>,
    dlc_appids: Option<&Value>,
) -> Result<bool, String> {
    if !is_int_digits(depot_id_str) {
        return Ok(false);
    }
    if !base_appid_str.is_empty() && depot_id_str == base_appid_str {
        return Ok(false);
    }
    // `meta = depot_meta or {}`: falsy non-dict values skip .get; truthy non-dict raises.
    let meta_ref: Option<&Value> = match depot_meta {
        Some(v) if py_truthy(v) => Some(v),
        _ => None,
    };
    if let Some(meta) = meta_ref
        && let Some(v) = meta_get(meta, "dlcappid")?
        && !py_truthy(v)
        && !matches!(v, Value::String(s) if py_strip(s).is_empty())
    {
        // non-empty falsy is impossible for str; nothing
    }
    let meta_dlc: String = match meta_ref {
        Some(meta) => {
            let raw = meta_get(meta, "dlcappid")?;
            let raw = raw.filter(|v| py_truthy(v));
            match raw {
                Some(v) => py_strip(&py_str(v)).to_string(),
                None => String::new(),
            }
        }
        None => String::new(),
    };
    if !base_appid_str.is_empty() && meta_dlc == base_appid_str {
        return Ok(false);
    }
    let dlc_set = dlc_set_from(dlc_appids)?;
    if dlc_set.iter().any(|d| d == depot_id_str) {
        return Ok(true);
    }
    if !meta_dlc.is_empty()
        && is_int_digits(&meta_dlc)
        && (dlc_set.is_empty() || dlc_set.iter().any(|d| d == &meta_dlc))
    {
        return Ok(true);
    }
    if let Some(meta) = meta_ref {
        let is_dlc = meta_get(meta, "is_dlc")?;
        if meta_truthy(is_dlc)
            && !(!base_appid_str.is_empty() && depot_id_str == base_appid_str)
            && base_depot_re().is_match(py_strip(desc)).eq(&false)
        {
            return Ok(true);
        }
        let meta_desc = meta_str(meta_get(meta, "desc")?);
        let meta_name = meta_str(meta_get(meta, "name")?);
        let full_text = format!("{desc} {meta_desc} {meta_name}").to_lowercase();
        if (full_text.contains("[dlc") || dlc_num_re().is_match(&full_text))
            && !base_depot_re().is_match(py_strip(desc))
        {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Port of `is_dlc_depot` (`src/utils/dlc_helpers.py:25`).
pub fn is_dlc_depot(
    depot_id: Value,
    desc: String,
    base_appid: Option<Value>,
    depot_meta: Option<Value>,
    dlc_appids: Option<Value>,
) -> Result<bool, String> {
    let depot_id_str = py_strip(&py_str(&depot_id)).to_string();
    let base = base_appid_str(base_appid.as_ref())?;
    is_dlc_depot_core(
        &depot_id_str,
        &desc,
        &base,
        depot_meta.as_ref(),
        dlc_appids.as_ref(),
    )
}

/// Port of `is_base_game_main_depot` (`src/utils/dlc_helpers.py:90`).
pub fn is_base_game_main_depot(
    depot_id: String,
    desc: String,
    base_appid: String,
    depot_meta: Option<Value>,
) -> Result<bool, String> {
    let depot_id_str = py_strip(&depot_id).to_string();
    let base_appid_str = if base_appid.is_empty() {
        String::new()
    } else {
        py_strip(&base_appid).to_string()
    };
    if !base_appid_str.is_empty() && depot_id_str == base_appid_str {
        return Ok(true);
    }
    let meta_ref: Option<&Value> = match &depot_meta {
        Some(v) if py_truthy(v) => Some(v),
        _ => None,
    };
    let meta_dlc: String = match meta_ref {
        Some(meta) => {
            let raw = meta_get(meta, "dlcappid")?;
            let raw = raw.filter(|v| py_truthy(v));
            match raw {
                Some(v) => py_strip(&py_str(v)).to_string(),
                None => String::new(),
            }
        }
        None => String::new(),
    };
    if !base_appid_str.is_empty() && meta_dlc == base_appid_str {
        return Ok(true);
    }
    if is_dlc_depot_core(
        &depot_id_str,
        &desc,
        &base_appid_str,
        depot_meta.as_ref(),
        None,
    )? {
        return Ok(false);
    }
    if let Some(meta) = meta_ref
        && matches!(meta, Value::Object(_))
    {
        let raw = meta_get(meta, "dlcappid")?;
        let raw = raw.filter(|v| py_truthy(v));
        let dlc_val = match raw {
            Some(v) => py_strip(&py_str(v)).to_string(),
            None => String::new(),
        };
        if dlc_val.is_empty() || dlc_val == base_appid_str {
            let is_dlc = meta_get(meta, "is_dlc")?;
            if !meta_truthy(is_dlc) {
                return Ok(true);
            }
        }
    }
    Ok(!desc.is_empty() && base_depot_re().is_match(py_strip(&desc)))
}

/// Port of `filter_dlc_depots_only` (`src/utils/dlc_helpers.py:128`).
pub fn filter_dlc_depots_only(
    depot_ids: Value,
    base_appid: Value,
    depots_meta: Option<Value>,
    dlc_appids: Option<Value>,
) -> Result<Vec<String>, String> {
    let appid_str = py_strip(&py_str(&base_appid)).to_string();
    let dlc_set = dlc_set_from(dlc_appids.as_ref())?;
    let meta_dict: Value = match depots_meta {
        Some(Value::Object(map)) => Value::Object(map),
        _ => Value::Object(Map::new()),
    };
    let items = iter_keys(&depot_ids)?;
    let mut filtered: Vec<String> = Vec::new();
    for d in items {
        let d_str = py_strip(&py_str(&d)).to_string();
        if !is_int_digits(&d_str) || d_str == appid_str || dlc_set.iter().any(|x| x == &d_str) {
            continue;
        }
        let mut d_meta = Value::Null;
        if let Value::Object(map) = &meta_dict {
            let first = map.get(&d_str).filter(|v| py_truthy(v));
            let chosen = first.or_else(|| {
                if is_int_digits(&d_str) {
                    map.get("0").filter(|v| py_truthy(v))
                } else {
                    None
                }
            });
            d_meta = chosen.cloned().unwrap_or(Value::Null);
        }
        let desc = match &d_meta {
            Value::Object(m) => m.get("desc").map(py_str).unwrap_or_default(),
            _ => String::new(),
        };
        let meta_opt = match &d_meta {
            Value::Object(m) if !m.is_empty() => Some(d_meta.clone()),
            _ => None,
        };
        let depots_meta_opt = match &meta_dict {
            Value::Object(m) if !m.is_empty() => Some(meta_dict.clone()),
            _ => None,
        };
        let _ = depots_meta_opt;
        let depot_for_dlc = if !dlc_set.is_empty() || !dlc_set.is_empty() {
            is_dlc_depot(
                Value::String(d_str.clone()),
                desc.clone(),
                Some(Value::String(appid_str.clone())),
                meta_opt.clone(),
                Some(Value::Array(
                    dlc_set.iter().map(|s| Value::String(s.clone())).collect(),
                )),
            )?
        } else {
            is_dlc_depot(
                Value::String(d_str.clone()),
                desc.clone(),
                Some(Value::String(appid_str.clone())),
                meta_opt.clone(),
                None,
            )?
        };
        if depot_for_dlc {
            filtered.push(d_str);
        } else if !is_base_game_main_depot(
            d_str.clone(),
            desc.clone(),
            appid_str.clone(),
            meta_opt.clone(),
        )? {
            let meta_empty = matches!(&meta_dict, Value::Object(m) if m.is_empty());
            if meta_empty {
                filtered.push(d_str);
            }
        }
    }
    Ok(filtered)
}
