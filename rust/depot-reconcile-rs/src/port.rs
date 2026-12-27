//! The Rust port of `src/core/tasks/depot_reconcile.py`.
//!
//! Return `Err` where the source throws or raises: the caller gets an error there too.

#![forbid(unsafe_code)]

use serde_json::{Map, Value};
use std::cmp::Reverse;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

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

fn is_format_char(c: char) -> bool {
    matches!(
        c as u32,
        0x00ad | 0x0600..=0x0605 | 0x061c | 0x06dd | 0x070f | 0x0890..=0x0891 | 0x08e2
            | 0x180e | 0x200b..=0x200f | 0x202a..=0x202e | 0x2060..=0x2064 | 0x2066..=0x206f
            | 0xfeff | 0xfff9..=0xfffb | 0x110bd | 0x110cd | 0x13430..=0x1343f
            | 0x1bca0..=0x1bca3 | 0x1d173..=0x1d17a | 0xe0001 | 0xe0020..=0xe007f
    )
}

// Python `repr()` of a str: quote choice, escapes and `str.isprintable()`.
fn py_repr_str(text: &str) -> String {
    let quote = if text.contains('\'') && !text.contains('"') {
        '"'
    } else {
        '\''
    };
    let mut out = String::with_capacity(text.len() + 2);
    out.push(quote);
    for c in text.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '\t' => out.push_str("\\t"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            c if c == quote => {
                out.push('\\');
                out.push(c);
            }
            c if c != ' ' && (c.is_control() || c.is_whitespace() || is_format_char(c)) => {
                let cp = c as u32;
                if cp < 0x100 {
                    out.push_str(&format!("\\x{cp:02x}"));
                } else if cp < 0x10000 {
                    out.push_str(&format!("\\u{cp:04x}"));
                } else {
                    out.push_str(&format!("\\U{cp:08x}"));
                }
            }
            c => out.push(c),
        }
    }
    out.push(quote);
    out
}

fn py_repr(value: &Value) -> String {
    match value {
        Value::String(text) => py_repr_str(text),
        other => py_str(other),
    }
}

fn py_str(value: &Value) -> String {
    match value {
        Value::Null => "None".to_string(),
        Value::Bool(flag) => (if *flag { "True" } else { "False" }).to_string(),
        Value::Number(number) => number.to_string(),
        Value::String(text) => text.clone(),
        Value::Array(items) => format!(
            "[{}]",
            items.iter().map(py_repr).collect::<Vec<_>>().join(", ")
        ),
        Value::Object(map) => {
            if let Some(inner) = map.get("$object").and_then(Value::as_object) {
                return format!(
                    "{{{}}}",
                    inner
                        .iter()
                        .map(|(k, v)| format!("{}: {}", py_repr_str(k), py_repr(v)))
                        .collect::<Vec<_>>()
                        .join(", ")
                );
            }
            if map.len() == 1 {
                if let Some(inner) = map.get("$tuple").and_then(Value::as_array) {
                    return format!(
                        "({})",
                        inner.iter().map(py_repr).collect::<Vec<_>>().join(", ")
                    );
                }
                if let Some(inner) = map.get("$int").and_then(Value::as_str) {
                    return inner.to_string();
                }
                if let Some(inner) = map.get("$float").and_then(Value::as_str) {
                    return inner.to_string();
                }
            }
            format!(
                "{{{}}}",
                map.iter()
                    .map(|(k, v)| format!("{}: {}", py_repr_str(k), py_repr(v)))
                    .collect::<Vec<_>>()
                    .join(", ")
            )
        }
    }
}

fn py_type_name(value: &Value) -> &'static str {
    match value {
        Value::Null => "NoneType",
        Value::Bool(_) => "bool",
        Value::Number(number) => {
            if number.is_f64() {
                "float"
            } else {
                "int"
            }
        }
        Value::String(_) => "str",
        Value::Array(_) => "list",
        Value::Object(map) => {
            if map.len() == 1 {
                if map.contains_key("$object") || map.contains_key("$dict") {
                    return "dict";
                }
                if let Some((key, inner)) = map.iter().next() {
                    return match key.as_str() {
                        "$int" => "int",
                        "$num" | "$float" => "float",
                        "$tuple" => "tuple",
                        "$set" => "set",
                        "$bytes" => "bytes",
                        "$path" => "PosixPath",
                        "$undefined" => "NoneType",
                        _ if inner.is_string() => "str",
                        _ => "dict",
                    };
                }
            }
            "dict"
        }
    }
}

fn as_py_dict(value: &Value) -> Result<Vec<(String, Value)>, String> {
    let Value::Object(map) = value else {
        return Err(format!(
            "TypeError: '{}' object is not iterable",
            py_type_name(value)
        ));
    };
    if map.len() == 1 {
        if let Some(inner) = map.get("$object").and_then(Value::as_object) {
            return Ok(inner.iter().map(|(k, v)| (k.clone(), v.clone())).collect());
        }
        if let Some(pairs) = map.get("$dict").and_then(Value::as_array) {
            let mut out = Vec::new();
            for pair in pairs.iter().filter_map(Value::as_array) {
                let Some(key) = pair.first() else { continue };
                let Some(val) = pair.get(1) else { continue };
                let key_text = match key {
                    Value::String(text) => text.clone(),
                    other => {
                        return Err(format!(
                            "TypeError: unhashable type: '{}'",
                            py_type_name(other)
                        ));
                    }
                };
                out.push((key_text, val.clone()));
            }
            return Ok(out);
        }
    }
    Ok(map.iter().map(|(k, v)| (k.clone(), v.clone())).collect())
}

fn dict_value(entries: Vec<(String, Value)>) -> Value {
    let mut map = Map::new();
    for (key, value) in entries {
        map.insert(key, value);
    }
    Value::Object(map)
}

fn installed_manifest_id_impl(install_path: Option<&str>, depot_id: &str) -> Option<String> {
    let install_path = install_path.filter(|p| !p.is_empty())?;
    let ddm_dir = Path::new(install_path).join(".DepotDownloader");
    if !ddm_dir.is_dir() {
        return None;
    }
    let prefix = format!("{depot_id}_");
    let entries = fs::read_dir(&ddm_dir).ok()?;
    let mut candidates: Vec<(u128, String)> = Vec::new();
    for entry in entries.flatten() {
        let Ok(name) = entry.file_name().into_string() else {
            continue;
        };
        if !(name.starts_with(&prefix) && name.ends_with(".manifest")) {
            continue;
        }
        let Ok(meta) = fs::metadata(ddm_dir.join(&name)) else {
            return None;
        };
        let Ok(modified) = meta.modified() else {
            return None;
        };
        let Ok(since) = modified.duration_since(SystemTime::UNIX_EPOCH) else {
            return None;
        };
        candidates.push((since.as_nanos(), name));
    }
    // Python sorts by getmtime descending; equal mtimes keep the listing order.
    candidates.sort_by_key(|entry| Reverse(entry.0));
    for (_, name) in candidates {
        let base = &name[..name.len() - ".manifest".len()];
        if let Some((_, rest)) = base.split_once('_') {
            return Some(rest.to_string());
        }
    }
    None
}

/// Port of `installed_manifest_id` (`src/core/tasks/depot_reconcile.py:29`).
pub fn installed_manifest_id(
    install_path: Option<String>,
    depot_id: String,
) -> Result<Option<String>, String> {
    Ok(installed_manifest_id_impl(
        install_path.as_deref(),
        &depot_id,
    ))
}

fn selected_depots(install_path: &str) -> Result<Option<Vec<String>>, String> {
    let meta_json: PathBuf = Path::new(install_path)
        .join(".DepotDownloader")
        .join("metadata.json");
    if !meta_json.exists() {
        return Ok(None);
    }
    let text = match fs::read_to_string(&meta_json) {
        Ok(text) => text,
        Err(_) => return Ok(None),
    };
    let Ok(data) = serde_json::from_str::<Value>(&text) else {
        return Ok(None);
    };
    let Value::Object(map) = &data else {
        return Err(format!(
            "AttributeError: '{}' object has no attribute 'get'",
            py_type_name(&data)
        ));
    };
    let selected = map.get("selected_depots_list");
    let Some(Value::Array(items)) = selected else {
        return Ok(None);
    };
    if items.is_empty() {
        return Ok(None);
    }
    Ok(Some(items.iter().map(py_str).collect()))
}

/// Port of `reconcile_saved_depots` (`src/core/tasks/depot_reconcile.py:71`).
pub fn reconcile_saved_depots(
    saved_depots: Value,
    install_path: Option<String>,
) -> Result<Value, String> {
    let path = install_path.as_deref().filter(|p| !p.is_empty());
    if !py_truthy(&saved_depots) || path.is_none_or(|p| !Path::new(p).is_dir()) {
        return Ok(Value::Object(Map::from_iter([(
            "$tuple".to_string(),
            Value::Array(vec![saved_depots, Value::Bool(false)]),
        )])));
    }
    let install_path = path.unwrap_or_default();
    let mut reconciled = as_py_dict(&saved_depots)?;
    let mut changed = false;

    if let Some(selected) = selected_depots(install_path)? {
        let kept: Vec<(String, Value)> = reconciled
            .iter()
            .filter(|(did, _)| selected.iter().any(|s| s == did))
            .cloned()
            .collect();
        let differs = kept.len() != reconciled.len()
            || kept
                .iter()
                .zip(reconciled.iter())
                .any(|((k1, v1), (k2, v2))| k1 != k2 || v1 != v2);
        if !kept.is_empty() && differs {
            reconciled = kept;
            changed = true;
        }
    }

    let keys: Vec<String> = reconciled.iter().map(|(did, _)| did.clone()).collect();
    for did in keys {
        let Some(installed) = installed_manifest_id_impl(Some(install_path), &did) else {
            continue;
        };
        if installed.is_empty() {
            continue;
        }
        if let Some((_, value)) = reconciled.iter_mut().find(|(k, _)| k == &did)
            && *value != Value::String(installed.clone())
        {
            *value = Value::String(installed);
            changed = true;
        }
    }

    Ok(Value::Object(Map::from_iter([(
        "$tuple".to_string(),
        Value::Array(vec![dict_value(reconciled), Value::Bool(changed)]),
    )])))
}
