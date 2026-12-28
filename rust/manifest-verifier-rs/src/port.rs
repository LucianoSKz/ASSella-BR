//! The Rust port of `src/utils/manifest_verifier.py`.
//!
//! Return `Err` where the source throws or raises: the caller gets an error there too.

#![forbid(unsafe_code)]

use serde_json::{Map, Value};

fn py_type_name(value: &Value) -> &'static str {
    match value {
        Value::Null => "NoneType",
        Value::Bool(_) => "bool",
        Value::Number(_) => "int",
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
        Value::Object(map) => {
            let inner = map.get("$object").or_else(|| map.get("$dict"));
            if let Some(inner) = inner {
                return inner.as_object().map_or_else(
                    || inner.as_array().is_some_and(|a| !a.is_empty()),
                    |m| !m.is_empty(),
                );
            }
            if map.len() != 1 {
                return !map.is_empty();
            }
            let Some((key, inner)) = map.iter().next() else {
                return false;
            };
            match key.as_str() {
                "$undefined" => false,
                "$int" | "$num" | "$float" => {
                    let text = inner.as_str().unwrap_or("");
                    text.parse::<f64>().is_ok_and(|f| f != 0.0)
                }
                "$tuple" | "$set" | "$bytes" | "$utf16" | "$codepoints" => {
                    inner.as_array().is_some_and(|a| !a.is_empty())
                }
                _ => true,
            }
        }
    }
}

fn py_str(value: &Value) -> String {
    match value {
        Value::Null => "None".to_string(),
        Value::Bool(true) => "True".to_string(),
        Value::Bool(false) => "False".to_string(),
        Value::String(s) => s.clone(),
        Value::Number(n) => n.to_string(),
        Value::Array(items) => {
            let parts: Vec<String> = items.iter().map(py_repr).collect();
            format!("[{}]", parts.join(", "))
        }
        Value::Object(map) => {
            for key in ["$int", "$float", "$num"] {
                if let Some(inner) = map.get(key).and_then(Value::as_str) {
                    return inner.to_string();
                }
            }
            if map.contains_key("$undefined") {
                return "None".to_string();
            }
            let parts: Vec<String> = map
                .iter()
                .map(|(k, v)| format!("'{k}': {}", py_repr(v)))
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

fn tuple_value(first: bool, message: &str) -> Value {
    Value::Object(Map::from_iter([(
        "$tuple".to_string(),
        Value::Array(vec![Value::Bool(first), Value::String(message.to_string())]),
    )]))
}

fn pairs(value: &Value) -> Option<Vec<(String, Value)>> {
    match value {
        Value::Object(map) => {
            if let Some(inner) = map.get("$object").and_then(Value::as_object) {
                return Some(inner.iter().map(|(k, v)| (k.clone(), v.clone())).collect());
            }
            if let Some(items) = map.get("$dict").and_then(Value::as_array) {
                return items
                    .iter()
                    .map(|pair| {
                        let pair = pair.as_array()?;
                        (pair.len() == 2).then(|| (py_str(&pair[0]), pair[1].clone()))
                    })
                    .collect();
            }
            Some(map.iter().map(|(k, v)| (k.clone(), v.clone())).collect())
        }
        _ => None,
    }
}

fn base_dir() -> std::path::PathBuf {
    let root = match std::env::var("XDG_DATA_HOME") {
        Ok(v) if !v.is_empty() => std::path::PathBuf::from(v),
        _ => match std::env::var("HOME") {
            Ok(v) if !v.is_empty() => std::path::PathBuf::from(v).join(".local/share"),
            _ => std::env::home_dir()
                .map_or_else(std::path::PathBuf::new, |h| h.join(".local/share")),
        },
    };
    root.join("ACCELA")
}

fn old_manifest_ids(app_id: &str) -> Vec<String> {
    let path = base_dir().join("depots").join(format!("{app_id}.depot"));
    let Ok(text) = std::fs::read_to_string(&path) else {
        return Vec::new();
    };
    text.lines()
        .map(str::trim)
        .filter(|line| line.contains(':'))
        .filter_map(|line| line.split(':').nth(1).map(|s| s.trim().to_string()))
        .collect()
}

/// Port of `verify_extracted_zip_manifest` (`src/utils/manifest_verifier.py:17`).
pub fn verify_extracted_zip_manifest(
    app_id: String,
    parsed_zip_data: Value,
    is_update: bool,
    expected_gids: Option<Value>,
    require_expected: bool,
) -> Result<Value, String> {
    verify_extracted_zip_manifest_cached(
        app_id,
        parsed_zip_data,
        is_update,
        expected_gids,
        require_expected,
        String::new(),
    )
}

/// `verify_extracted_zip_manifest` with the `latest_steam_manifest_id/{appid}` QSettings value
/// read by the Python binding.
pub fn verify_extracted_zip_manifest_cached(
    app_id: String,
    parsed_zip_data: Value,
    is_update: bool,
    expected_gids: Option<Value>,
    require_expected: bool,
    latest_steam_id: String,
) -> Result<Value, String> {
    if !py_truthy(&parsed_zip_data) {
        return Ok(tuple_value(false, "Parsed zip data is empty or invalid."));
    }
    // The original stats the depot file before touching parsed_zip_data, so a
    // name that is too long raises OSError here even for a non-dict argument.
    let depot_path = base_dir().join("depots").join(format!("{app_id}.depot"));
    if let Err(error) = std::fs::metadata(&depot_path)
        && error.raw_os_error() == Some(36)
    {
        let message = format!("[Errno 36] File name too long: '{}'", depot_path.display());
        return Err(serde_json::json!({"$error": {"type": "OSError", "message": message, "args": [36, "File name too long"], "filename": depot_path}}).to_string());
    }
    let old_ids = old_manifest_ids(&app_id);
    if !matches!(parsed_zip_data, Value::Object(_)) {
        return Err(format!(
            "AttributeError: '{}' object has no attribute 'get'",
            py_type_name(&parsed_zip_data)
        ));
    }
    let manifests = match parsed_zip_data.as_object().and_then(|m| {
        m.get("$object")
            .and_then(Value::as_object)
            .unwrap_or(m)
            .get("manifests")
            .cloned()
    }) {
        Some(v) => v,
        None => Value::Object(Map::new()),
    };
    let new_pairs = match &manifests {
        Value::Object(_) => pairs(&manifests).unwrap_or_default(),
        other => {
            return Err(format!(
                "AttributeError: '{}' object has no attribute 'values'",
                py_type_name(other)
            ));
        }
    };
    let new_ids: Vec<String> = new_pairs.iter().map(|(_, v)| py_str(v)).collect();

    let expected_truthy = expected_gids.as_ref().is_some_and(py_truthy);
    if !expected_truthy
        && !latest_steam_id.is_empty()
        && !new_ids.iter().any(|id| id == &latest_steam_id)
    {
        return Ok(tuple_value(
            false,
            &format!(
                "The downloaded manifest does not contain the latest Steam manifest ID ({}).",
                latest_steam_id
            ),
        ));
    }
    if let Some(expected) = expected_gids.filter(py_truthy) {
        let expected_pairs = pairs(&expected).ok_or_else(|| {
            format!(
                "AttributeError: '{}' object has no attribute 'items'",
                py_type_name(&expected)
            )
        })?;
        let expected: Vec<(String, String)> = expected_pairs
            .into_iter()
            .map(|(k, v)| (k, py_str(&v)))
            .collect();
        if require_expected {
            let mut missing: Vec<&str> = expected
                .iter()
                .map(|(k, _)| k.as_str())
                .filter(|did| !new_pairs.iter().any(|(k, _)| k == did))
                .collect();
            missing.sort_unstable();
            if !missing.is_empty() {
                let shown: Vec<&str> = missing.iter().take(8).copied().collect();
                return Ok(tuple_value(
                    false,
                    &format!(
                        "Required depot manifests are missing: {}.",
                        shown.join(", ")
                    ),
                ));
            }
        }
        let mut mismatched: Vec<&str> = expected
            .iter()
            .filter(|(did, gid)| new_pairs.iter().any(|(k, v)| k == did && &py_str(v) != gid))
            .map(|(did, _)| did.as_str())
            .collect();
        mismatched.sort_unstable();
        if !mismatched.is_empty() {
            let shown: Vec<&str> = mismatched.iter().take(8).copied().collect();
            return Ok(tuple_value(
                false,
                &format!(
                    "The downloaded manifest does not match the live Steam GID for {} depot(s): {}.",
                    mismatched.len(),
                    shown.join(", ")
                ),
            ));
        }
    }

    if is_update && !old_ids.is_empty() && new_ids.iter().all(|id| old_ids.contains(id)) {
        return Ok(tuple_value(
            false,
            "The downloaded manifest is identical to the currently installed version.",
        ));
    }
    Ok(tuple_value(true, ""))
}
