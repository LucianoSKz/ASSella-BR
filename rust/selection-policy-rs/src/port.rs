//! The Rust port of `src/ui/dialogs/depot_selection/selection_policy.py`.
//!
//! Return `Err` where the source throws or raises: the caller gets an error there too.

#![forbid(unsafe_code)]

use regex::Regex;
use serde_json::{Map, Value};
use std::sync::OnceLock;

fn re(pattern: &str) -> Regex {
    // INFALLIBLE: fixed pattern, no user input.
    Regex::new(pattern).expect("fixed regex")
}

fn dlc_num_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| re(r"(?i)\bDLC\s+\d+"))
}

fn dlc_num_lower_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| re(r"(?i)\bdlc\s+\d+"))
}

fn all_dlcs_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| re(r"(?i)\s*\(All DLCs\)"))
}

fn base_game_only_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| re(r"(?i)\s*\(Base Game Only\)"))
}

fn base_depot_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| re(r"(?i)^(?:\[(?:WINDOWS|LINUX|MACOS|OSX|ALL)\]\s*)?Depot\s*\d+$"))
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

fn is_undefined_marker(value: &Value) -> bool {
    matches!(value, Value::Object(map) if map.contains_key("$undefined"))
}

fn py_str(value: &Value) -> String {
    match value {
        Value::Null => "None".to_string(),
        Value::Bool(true) => "True".to_string(),
        Value::Bool(false) => "False".to_string(),
        Value::Number(n) => n.to_string(),
        Value::String(s) => s.clone(),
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
        Value::Array(items) => {
            let parts: Vec<String> = items.iter().map(py_repr).collect();
            format!("[{}]", parts.join(", "))
        }
    }
}

fn py_repr(value: &Value) -> String {
    match value {
        Value::String(s) => format!("'{}'", s.replace('\\', "\\\\").replace('\'', "\\'")),
        other => py_str(other),
    }
}

/// List/dict truthiness for an argument the source indexes or iterates.
fn as_dict<'a>(value: &'a Value, name: &str) -> Result<&'a Map<String, Value>, String> {
    match value {
        Value::Object(map) if !is_undefined_marker(value) => Ok(map),
        Value::Object(_) => {
            Err("AttributeError: 'function' object has no attribute 'get'".to_string())
        }
        other => Err(format!(
            "TypeError: argument '{name}': '{}' object is not subscriptable",
            py_type_name(other)
        )),
    }
}

fn is_int_digits(text: &str) -> bool {
    !text.is_empty() && text.chars().all(|c| c.is_ascii_digit())
}

fn py_instance_name(value: &Value) -> String {
    match value {
        Value::Null => "None".to_string(),
        other => py_type_name(other).to_string(),
    }
}

/// Argument extraction of the Rust helper the original calls: a non-string
/// `depot_id` or `desc` raises TypeError before the body runs.
fn extracted_str(value: &Value) -> Result<String, String> {
    match value {
        Value::String(s) => Ok(s.clone()),
        Value::Null => Err("TypeError: 'None' is not an instance of 'str'".to_string()),
        other => Err(format!(
            "TypeError: '{}' object is not an instance of 'str'",
            py_type_name(other)
        )),
    }
}

/// `re.sub` only accepts real strings; anything else raises TypeError.
fn regex_str(value: &Value) -> Result<String, String> {
    match value {
        Value::String(s) => Ok(s.clone()),
        other => Err(format!(
            "TypeError: expected string or bytes-like object, got '{}'",
            py_type_name(other)
        )),
    }
}

fn require_str(value: &Value, method: &str) -> Result<String, String> {
    match value {
        Value::String(s) => Ok(s.clone()),
        other => Err(format!(
            "AttributeError: '{}' object has no attribute '{method}'",
            py_type_name(other)
        )),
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

fn meta_truthy(found: Option<&Value>) -> bool {
    found.is_some_and(py_truthy)
}

fn meta_str(found: Option<&Value>) -> String {
    match found {
        Some(v) if py_truthy(v) => py_str(v),
        _ => String::new(),
    }
}

/// Port of `is_dlc_depot` (`src/utils/dlc_helpers.py:24`) for the no-meta, no-list case.
fn is_dlc_depot_core(depot_id_str: &str, desc: &str, base: &str) -> bool {
    if !is_int_digits(depot_id_str) {
        return false;
    }
    if !base.is_empty() && depot_id_str == base {
        return false;
    }
    let full_text = desc.to_lowercase();
    (full_text.contains("[dlc") || dlc_num_lower_re().is_match(&full_text))
        && !base_depot_re().is_match(py_strip(desc))
}

/// Port of `is_base_game_main_depot` (`src/utils/dlc_helpers.py:90`) without `depot_meta`.
fn is_base_game_main_depot(depot_id: &str, desc: &str, base_appid: &str) -> bool {
    let depot_id_str = py_strip(depot_id);
    let base = if base_appid.is_empty() {
        ""
    } else {
        py_strip(base_appid)
    };
    if !base.is_empty() && depot_id_str == base {
        return true;
    }
    if is_dlc_depot_core(depot_id_str, desc, base) {
        return false;
    }
    !desc.is_empty() && base_depot_re().is_match(py_strip(desc))
}

/// Port of `counts_toward_select_all` (`src/ui/dialogs/depot_selection/selection_policy.py:43`).
pub fn counts_toward_select_all(role: Value, hidden: bool) -> Result<bool, String> {
    let role = match role {
        Value::String(s) => s,
        other => py_str(&other),
    };
    let non_selectable = role == "expander" || role == "missing";
    Ok(!non_selectable && !hidden)
}

type Hits<'a> = Vec<(String, &'a Value)>;

/// Port of `depot_data` (`src/ui/dialogs/depot_selection/selection_policy.py:56`).
pub fn depot_data(depots: Value, depot_id: Value) -> Result<Value, String> {
    let key = py_str(&depot_id);
    let (mut string_hits, mut int_hits): (Hits, Hits) = (Vec::new(), Vec::new());
    match &depots {
        // A dict with non-string keys arrives as `$dict` pairs; the original
        // looks the string key up first and the int one second.
        Value::Object(map) => match map.get("$dict").and_then(Value::as_array) {
            Some(pairs) => {
                for pair in pairs.iter().filter_map(Value::as_array) {
                    let (Some(source), Some(value)) = (pair.first(), pair.get(1)) else {
                        continue;
                    };
                    match source {
                        Value::String(s) => string_hits.push((s.clone(), value)),
                        other => int_hits.push((py_str(other), value)),
                    }
                }
            }
            None => {
                for (k, v) in map {
                    string_hits.push((k.clone(), v));
                }
            }
        },
        other => {
            return Err(format!(
                "AttributeError: '{}' object has no attribute 'get'",
                py_type_name(other)
            ));
        }
    }
    let found = string_hits
        .iter()
        .find(|(k, v)| *k == key && py_truthy(v))
        .or_else(|| {
            if is_int_digits(&key) {
                int_hits.iter().find(|(k, v)| *k == key && py_truthy(v))
            } else {
                None
            }
        });
    Ok(found.map_or_else(|| Value::Object(Map::new()), |(_, value)| (*value).clone()))
}

/// Port of `is_dlc_row` (`src/ui/dialogs/depot_selection/selection_policy.py:90`).
pub fn is_dlc_row(
    depot_id: Value,
    desc: Value,
    config_text: Value,
    data: Value,
    app_id: Value,
) -> Result<bool, String> {
    let data_map = as_dict(&data, "data")?;
    let is_dlc = data.get("is_dlc").is_some_and(py_truthy)
        || require_str(&desc, "lower")?
            .to_lowercase()
            .contains("[dlc]")
        || require_str(&config_text, "lower")?
            .to_lowercase()
            .contains("[dlc]")
        || dlc_num_re().is_match(&require_str(&desc, "lower")?)
        || dlc_num_re().is_match(&require_str(&config_text, "lower")?)
        || meta_truthy(data_map.get("dlcappid"));
    if !is_dlc {
        return Ok(false);
    }
    let base_appid = py_str(&app_id);
    Ok(!is_base_game_main_depot(
        &extracted_str(&depot_id)?,
        &extracted_str(&desc)?,
        &base_appid,
    ))
}

/// Port of `platform_label` (`src/ui/dialogs/depot_selection/selection_policy.py:201`).
pub fn platform_label(platform: String) -> Result<String, String> {
    Ok(if platform == "linux" {
        "Linux (Native)".to_string()
    } else {
        "Windows (Proton)".to_string()
    })
}

/// Port of `edition_clean_name` (`src/ui/dialogs/depot_selection/selection_policy.py:206`).
pub fn edition_clean_name(edition: Value) -> Result<String, String> {
    let map = as_dict(&edition, "edition")?;
    let full_name = match map.get("name") {
        Some(v) if py_truthy(v) => regex_str(v)?,
        _ => match map.get("short_name") {
            Some(v) => regex_str(v)?,
            None => "Edition".to_string(),
        },
    };
    let clean = all_dlcs_re().replace_all(&full_name, "");
    let clean = base_game_only_re().replace_all(&clean, "");
    Ok(py_strip(&clean).to_string())
}

/// Port of `edition_button_text` (`src/ui/dialogs/depot_selection/selection_policy.py:213`).
///
/// `multi_platform` defaults to `False` in the source.
pub fn edition_button_text(edition: Value, multi_platform: bool) -> Result<String, String> {
    let clean_name = edition_clean_name(edition.clone())?;
    let map = as_dict(&edition, "edition")?;
    let plat = match map.get("platform") {
        Some(v) if py_truthy(v) => py_str(v),
        _ => String::new(),
    };
    let btn_text = if multi_platform {
        let prefix = if plat == "linux" { "Linux: " } else { "Win: " };
        format!("{prefix}{clean_name} ▾")
    } else {
        format!("{clean_name} ▾")
    };
    if btn_text.chars().count() > 42 {
        let head: String = btn_text.chars().take(38).collect();
        return Ok(format!("{}... ▾", py_strip(&head)));
    }
    Ok(btn_text)
}

/// Port of `edition_button_tooltip` (`src/ui/dialogs/depot_selection/selection_policy.py:228`).
pub fn edition_button_tooltip(edition: Value) -> Result<String, String> {
    let clean_name = edition_clean_name(edition.clone())?;
    let map = as_dict(&edition, "edition")?;
    let plat = match map.get("platform") {
        Some(v) if py_truthy(v) => require_str(v, "capitalize")?,
        _ => String::new(),
    };
    let capped = capitalize(&plat);
    Ok(if plat.is_empty() {
        clean_name
    } else {
        format!("{capped}: {clean_name}")
    })
}

fn capitalize(text: &str) -> String {
    let mut chars = text.chars();
    match chars.next() {
        Some(first) => {
            let upper: String = first.to_uppercase().collect();
            upper + chars.as_str()
        }
        None => String::new(),
    }
}
