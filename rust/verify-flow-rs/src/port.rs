//! The Rust port of `src/core/verify_flow.py` (live GID resolution).
//!
//! Return `Err` where the source throws or raises: the caller gets an error there too.

#![forbid(unsafe_code)]

use serde_json::{Map, Value};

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

fn is_marker(map: &Map<String, Value>, name: &str) -> bool {
    map.len() == 1 && map.contains_key(name)
}

fn py_truthy(value: &Value) -> bool {
    match value {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => {
            if let Some(i) = n.as_i64() {
                i != 0
            } else if let Some(f) = n.as_f64() {
                f != 0.0
            } else {
                true
            }
        }
        Value::String(s) => !s.is_empty(),
        Value::Array(items) => !items.is_empty(),
        Value::Object(map) => {
            if let Some(inner) = map.get("$int").and_then(Value::as_str) {
                return inner.trim_start_matches('-').chars().any(|c| c != '0');
            }
            if let Some(inner) = map.get("$float").and_then(Value::as_str) {
                return inner.parse::<f64>().map(|f| f != 0.0).unwrap_or(true);
            }
            if map.contains_key("$undefined") {
                return false;
            }
            !map.is_empty()
        }
    }
}

fn py_isspace(c: char) -> bool {
    c.is_whitespace() || ('\u{1c}'..='\u{1f}').contains(&c)
}

fn py_strip(text: &str) -> &str {
    text.trim_matches(py_isspace)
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
            if map.contains_key("$undefined") {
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
        Value::String(s) => format!("'{}'", s.replace('\\', "\\\\").replace('\'', "\\'")),
        other => py_str(other),
    }
}

fn is_empty_gid(value: &Value) -> bool {
    match value {
        Value::Null => true,
        Value::Bool(false) => false,
        Value::Number(n) => {
            if let Some(i) = n.as_i64() {
                i == 0
            } else {
                n.as_f64().is_some_and(|f| f == 0.0)
            }
        }
        Value::String(s) => s.is_empty() || s == "0",
        _ => false,
    }
}

/// `utils.branch_helpers.resolve_branch_manifest_gid(dinfo, branch)`.
fn resolve_branch_manifest_gid(dinfo: &Value, branch: &str) -> Option<String> {
    let Value::Object(map) = dinfo else {
        return None;
    };
    let branch = if branch.is_empty() { "public" } else { branch };

    if let Some(Value::Object(manifests)) = map.get("manifests")
        && let Some(entry) = manifests.get(branch)
    {
        let gid = match entry {
            Value::Object(m) => m.get("gid").unwrap_or(&Value::Null).clone(),
            other => other.clone(),
        };
        if !is_empty_gid(&gid) {
            return Some(py_str(&gid));
        }
    }

    if branch == "public" {
        let mut public_gid = map.get("manifest_id").cloned().unwrap_or(Value::Null);
        if is_empty_gid(&public_gid)
            && let Some(Value::Object(manifests)) = map.get("manifests")
            && let Some(entry) = manifests.get("public")
        {
            public_gid = match entry {
                Value::Object(m) => m.get("gid").unwrap_or(&Value::Null).clone(),
                other => other.clone(),
            };
        }
        if !is_empty_gid(&public_gid) {
            return Some(py_str(&public_gid));
        }
    }
    None
}

/// Port of `resolve_live_gids` (`src/core/verify_flow.py:306`).
pub fn resolve_live_gids(live_depots: Option<Value>, branch: String) -> Result<Value, String> {
    let branch_used = if branch.is_empty() {
        "public".to_string()
    } else {
        branch
    };
    // `(live_depots or {}).items()`: falsy values become an empty table.
    let table: Value = match live_depots {
        Some(value) if py_truthy(&value) => value,
        _ => Value::Object(Map::new()),
    };
    let Value::Object(entries) = &table else {
        return Err(format!(
            "AttributeError: '{}' object has no attribute 'items'",
            py_type_name(&table)
        ));
    };

    let mut out = Map::new();
    for (did, dinfo) in entries {
        if let Some(gid) = resolve_branch_manifest_gid(dinfo, &branch_used) {
            out.insert(did.clone(), Value::String(gid));
        }
    }
    Ok(Value::Object(out))
}
