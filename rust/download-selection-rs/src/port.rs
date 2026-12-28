//! The Rust port of `utils/download_selection.py`.
//!
//! Return `Err` where the source throws or raises: the caller gets an error there too.

#![forbid(unsafe_code)]

use serde_json::{Map, Value, json};

const INVALID_TARGET: &str = "invalid depot target in download selection";
const PINNED_NEEDS_BUILD: &str = "pinned download selection requires a known build_id";
const REQUIRED_NEEDS_BUILD: &str = "required download selection requires a known build_id";
const INVALID_SELECTION: &str = "invalid accepted download selection";
const TARGET_FIELDS: [&str; 3] = ["manifests", "_live_gids", "manifest_overrides"];
const SELECTION_KEYS: [&str; 5] = ["branch", "build_id", "targets", "require_proxy", "pinned"];

fn py_truthy(value: &Value) -> bool {
    match value {
        Value::Null => false,
        Value::Bool(flag) => *flag,
        Value::Number(number) => number.as_f64().is_some_and(|f| f != 0.0),
        Value::String(text) => !text.is_empty(),
        Value::Array(items) => !items.is_empty(),
        Value::Object(map) => !map.is_empty(),
    }
}

fn py_isspace(c: char) -> bool {
    c.is_whitespace() || ('\u{1c}'..='\u{1f}').contains(&c)
}

fn py_strip(text: &str) -> &str {
    text.trim_matches(py_isspace)
}

fn positive_uint64_id_value(value: &Value) -> Option<String> {
    match value {
        Value::Bool(_) => None,
        Value::Number(number) => {
            let integer = number.as_u64()?;
            if integer > 0 {
                Some(integer.to_string())
            } else {
                None
            }
        }
        Value::String(text) => {
            let text = py_strip(text);
            if text.is_empty() || !text.bytes().all(|b| b.is_ascii_digit()) {
                return None;
            }
            let normalized = text.trim_start_matches('0');
            if normalized.is_empty() || normalized.len() > 20 {
                return None;
            }
            let number: u64 = normalized.parse().ok()?;
            if number > 0 {
                Some(number.to_string())
            } else {
                None
            }
        }
        Value::Object(map) if map.len() == 1 && map.contains_key("$int") => {
            let digits = map.get("$int").and_then(Value::as_str)?;
            if digits.is_empty()
                || digits.starts_with('-')
                || !digits.bytes().all(|b| b.is_ascii_digit())
            {
                return None;
            }
            let normalized = digits.trim_start_matches('0');
            if normalized.is_empty() || normalized.len() > 20 {
                return None;
            }
            let number: u64 = normalized.parse().ok()?;
            if number > 0 {
                Some(number.to_string())
            } else {
                None
            }
        }
        _ => None,
    }
}

fn is_blank(value: Option<&Value>) -> bool {
    match value {
        None | Some(Value::Null) => true,
        Some(Value::String(text)) => py_strip(text).is_empty(),
        _ => false,
    }
}

fn carrier_branch(carrier: &Map<String, Value>) -> Option<String> {
    match carrier.get("branch") {
        Some(Value::String(text)) if !py_strip(text).is_empty() => Some(py_strip(text).to_string()),
        _ => None,
    }
}

fn explicit_pin(carrier: &Map<String, Value>) -> (bool, bool) {
    if let Some(value) = carrier.get("pin_build")
        && !matches!(value, Value::Null)
    {
        return (true, py_truthy(value));
    }
    if let Some(value) = carrier.get("_pin_build")
        && !matches!(value, Value::Null)
    {
        return (true, py_truthy(value));
    }
    (false, false)
}

fn explicit_build(carrier: &Map<String, Value>) -> (bool, Option<String>) {
    let (pin_present, pin_value) = explicit_pin(carrier);
    if pin_present
        && pin_value
        && carrier.contains_key("pinned_build_id")
        && carrier
            .get("pinned_build_id")
            .is_some_and(|v| !matches!(v, Value::Null))
    {
        return (
            true,
            carrier
                .get("pinned_build_id")
                .and_then(positive_uint64_id_value),
        );
    }
    if carrier.contains_key("buildid") {
        return (
            true,
            carrier.get("buildid").and_then(positive_uint64_id_value),
        );
    }
    (false, None)
}

fn freeze_accepted_selection_values(
    branch: Option<&Value>,
    targets: Option<&Value>,
    build_id: Option<&Value>,
    pinned: Option<&Value>,
    require_proxy: bool,
) -> Result<Value, String> {
    let clean_branch = match branch {
        Some(Value::String(text)) if !py_strip(text).is_empty() => py_strip(text).to_string(),
        _ => "public".to_string(),
    };
    let Some(Value::Object(targets_map)) = targets else {
        return Err(format!("ValueError: {INVALID_TARGET}"));
    };
    let mut clean_targets = Map::new();
    for (raw_depot, raw_gid) in targets_map {
        let depot = positive_uint64_id_value(&Value::String(raw_depot.clone()));
        let gid = positive_uint64_id_value(raw_gid);
        let (Some(depot), Some(gid)) = (depot, gid) else {
            return Err(format!("ValueError: {INVALID_TARGET}"));
        };
        clean_targets.insert(depot, Value::String(gid));
    }
    let clean_build = build_id.and_then(positive_uint64_id_value);
    let clean_pinned = pinned.is_some_and(py_truthy);
    if clean_pinned && clean_build.is_none() {
        return Err(format!("ValueError: {PINNED_NEEDS_BUILD}"));
    }
    if require_proxy && !clean_targets.is_empty() && clean_build.is_none() {
        return Err(format!("ValueError: {REQUIRED_NEEDS_BUILD}"));
    }
    Ok(json!({
        "branch": clean_branch,
        "build_id": clean_build,
        "targets": clean_targets,
        "require_proxy": require_proxy,
        "pinned": clean_pinned,
    }))
}

fn bool_field(carrier: &Map<String, Value>, key: &str) -> bool {
    carrier.get(key).is_some_and(py_truthy)
}

fn mapping_field<'a>(carrier: &'a Map<String, Value>, key: &str) -> Option<&'a Map<String, Value>> {
    match carrier.get(key) {
        Some(Value::Object(map)) => Some(map),
        _ => None,
    }
}

/// Port of `positive_uint64_id` (`utils/download_selection.py:114`).
pub fn positive_uint64_id(value: Value) -> Result<Value, String> {
    Ok(match positive_uint64_id_value(&value) {
        Some(text) => Value::String(text),
        None => Value::Null,
    })
}

/// Port of `freeze_accepted_selection` (`utils/download_selection.py:322`).
pub fn freeze_accepted_selection(
    branch: Value,
    targets: Value,
    build_id: Value,
    pinned: Value,
    require_proxy: Value,
) -> Result<Value, String> {
    freeze_accepted_selection_values(
        Some(&branch),
        Some(&targets),
        Some(&build_id),
        Some(&pinned),
        py_truthy(&require_proxy),
    )
}

/// Port of `apply_accepted_selection` (`utils/download_selection.py:368`).
pub fn apply_accepted_selection(job_data: Value, selection: Value) -> Result<Value, String> {
    let (Value::Object(job), Value::Object(selection)) = (&job_data, &selection) else {
        return Err(format!("ValueError: {INVALID_SELECTION}"));
    };
    if SELECTION_KEYS
        .iter()
        .any(|key| !selection.contains_key(*key))
    {
        return Err(format!("ValueError: {INVALID_SELECTION}"));
    }
    let effective_require = bool_field(job, "_require_proxy")
        || bool_field(job, "require_proxy")
        || bool_field(selection, "require_proxy");
    let frozen = freeze_accepted_selection_values(
        selection.get("branch"),
        selection.get("targets"),
        selection.get("build_id"),
        selection.get("pinned"),
        effective_require,
    )?;
    let Some(frozen_map) = frozen.as_object() else {
        return Err(format!("ValueError: {INVALID_SELECTION}"));
    };
    let accepted = frozen_map
        .get("targets")
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default();
    let frozen_branch = frozen_map.get("branch").cloned().unwrap_or(Value::Null);
    let frozen_build = frozen_map.get("build_id").cloned().unwrap_or(Value::Null);
    let frozen_pinned = frozen_map.get("pinned").is_some_and(py_truthy);
    let frozen_require = frozen_map.get("require_proxy").is_some_and(py_truthy);

    let mut result = job.clone();
    result.insert("branch".to_string(), frozen_branch.clone());
    result.insert(
        "manifest_overrides".to_string(),
        Value::Object(accepted.clone()),
    );
    result.insert("_live_gids".to_string(), Value::Object(accepted.clone()));

    let file_job = frozen_pinned || (frozen_require && !accepted.is_empty());
    let job_branch = carrier_branch(job);
    let (job_build_present, job_build) = explicit_build(job);
    let accepted_build = frozen_build.as_str().map(str::to_string);
    let identity_match = job_build_present
        && job_build.is_some()
        && accepted_build.is_some()
        && job_branch.as_deref() == frozen_branch.as_str()
        && job_build == accepted_build;
    if file_job && !identity_match {
        result.insert("manifests".to_string(), Value::Object(accepted.clone()));
    } else {
        let mut merged = Map::new();
        if let Some(existing) = job.get("manifests").and_then(Value::as_object) {
            for (raw_depot, gid) in existing {
                if let Some(depot) = positive_uint64_id_value(&Value::String(raw_depot.clone()))
                    && accepted.contains_key(&depot)
                {
                    continue;
                }
                merged.insert(raw_depot.clone(), gid.clone());
            }
        }
        for (key, value) in &accepted {
            merged.insert(key.clone(), value.clone());
        }
        result.insert("manifests".to_string(), Value::Object(merged));
    }

    if !matches!(frozen_build, Value::Null) {
        result.insert("buildid".to_string(), frozen_build.clone());
    }
    result.insert("_require_proxy".to_string(), Value::Bool(frozen_require));
    result.insert("require_proxy".to_string(), Value::Bool(frozen_require));

    if frozen_pinned {
        result.insert("pin_build".to_string(), Value::Bool(true));
        result.insert("_pin_build".to_string(), Value::Bool(true));
        result.insert("pinned_build_id".to_string(), frozen_build.clone());
        result.insert("is_rollback".to_string(), Value::Bool(true));
        result.insert("_is_rollback".to_string(), Value::Bool(true));
    } else {
        result.insert("pin_build".to_string(), Value::Bool(false));
        result.insert("_pin_build".to_string(), Value::Bool(false));
        result.remove("pinned_build_id");
    }

    result.insert(
        "_accepted_selection".to_string(),
        Value::Object(frozen_map.clone()),
    );
    result.insert(
        "selected_depots_list".to_string(),
        Value::Array(accepted.keys().map(|k| Value::String(k.clone())).collect()),
    );

    Ok(Value::Object(result))
}
