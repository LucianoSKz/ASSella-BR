//! The Rust port of `utils/depot_platforms.py`.
//!
//! Return `Err` where the source throws or raises: the caller gets an error there too.

#![forbid(unsafe_code)]

use serde_json::Value;

const PLATFORMS: [&str; 4] = ["windows", "linux", "macos", "android"];
const DECK_WORDS: [&str; 4] = ["deck", "steamdeck", "steam_deck", "steam-deck"];
const ALL_WORDS: [&str; 6] = [
    "all",
    "multi",
    "shared",
    "common",
    "crossplatform",
    "cross-platform",
];

fn platform_alias(token: &str) -> Option<&'static str> {
    Some(match token {
        "windows" | "win" | "win32" | "win64" => "windows",
        "linux" | "linux32" | "linux64" => "linux",
        "macos" | "macosx" | "mac" | "osx" | "apple" | "darwin" => "macos",
        "android" => "android",
        _ => return None,
    })
}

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

fn py_string(value: &Value) -> String {
    match value {
        Value::Null => "None".to_string(),
        Value::Bool(flag) => (if *flag { "True" } else { "False" }).to_string(),
        Value::Number(number) => number.to_string(),
        Value::String(text) => text.clone(),
        Value::Array(items) => format!(
            "[{}]",
            items.iter().map(py_repr).collect::<Vec<_>>().join(", ")
        ),
        Value::Object(map) => format!(
            "{{{}}}",
            map.iter()
                .map(|(k, v)| format!("'{}': {}", k, py_repr(v)))
                .collect::<Vec<_>>()
                .join(", ")
        ),
    }
}

fn py_repr(value: &Value) -> String {
    match value {
        Value::String(text) => format!("'{}'", text.replace('\\', "\\\\").replace('\'', "\\'")),
        other => py_string(other),
    }
}

fn tokens(text: &str) -> Vec<String> {
    let lower = text.to_lowercase();
    let mut out = Vec::new();
    let mut current = String::new();
    for ch in lower.chars() {
        if ch.is_ascii_lowercase() || ch.is_ascii_digit() || matches!(ch, '_' | '+' | '-') {
            current.push(ch);
        } else if !current.is_empty() {
            out.push(std::mem::take(&mut current));
        }
    }
    if !current.is_empty() {
        out.push(current);
    }
    out.into_iter()
        .flat_map(|tok| {
            tok.split('+')
                .filter(|part| !part.is_empty())
                .map(str::to_string)
                .collect::<Vec<_>>()
        })
        .collect()
}

fn config_of(data: &Value) -> Option<&Value> {
    data.get("config").filter(|cfg| cfg.is_object())
}

fn normalized_platform(platform: &str) -> Option<&'static str> {
    platform_alias(platform.trim().to_lowercase().as_str())
}

fn ordered(found: &[&'static str]) -> Vec<&'static str> {
    PLATFORMS
        .iter()
        .copied()
        .filter(|p| found.contains(p))
        .collect()
}

fn is_steamdeck_value(data: &Value) -> bool {
    if !data.is_object() {
        return false;
    }
    let cfg = config_of(data);
    for value in [data.get("steamdeck"), cfg.and_then(|c| c.get("steamdeck"))]
        .into_iter()
        .flatten()
    {
        match value {
            Value::Bool(true) => return true,
            Value::String(text)
                if matches!(text.trim().to_lowercase().as_str(), "1" | "true" | "yes") =>
            {
                return true;
            }
            Value::Number(number) if number.as_i64() == Some(1) && number.is_i64() => {
                return true;
            }
            _ => {}
        }
    }
    let text: String = ["oslist", "desc", "name"]
        .iter()
        .map(|key| {
            data.get(*key)
                .filter(|v| py_truthy(v))
                .map(py_string)
                .unwrap_or_default()
        })
        .collect::<Vec<_>>()
        .join(" ");
    tokens(&text)
        .iter()
        .any(|t| DECK_WORDS.contains(&t.as_str()))
        || text.to_lowercase().replace('-', " ").contains("steam deck")
}

fn fallback_platforms(data: &Value) -> Vec<&'static str> {
    let desc = data
        .get("desc")
        .filter(|v| py_truthy(v))
        .map(py_string)
        .unwrap_or_default();
    let name = data
        .get("name")
        .filter(|v| py_truthy(v))
        .map(py_string)
        .unwrap_or_default();
    let text = format!("{desc} {name}");
    let mut found: Vec<&'static str> = Vec::new();
    for t in tokens(&text) {
        if let Some(platform) = platform_alias(&t)
            && !found.contains(&platform)
        {
            found.push(platform);
        }
    }
    if text.to_lowercase().contains(".exe") && !found.contains(&"windows") {
        found.push("windows");
    }
    if !found.is_empty() {
        return ordered(&found);
    }
    if is_steamdeck_value(data) {
        vec!["linux"]
    } else {
        Vec::new()
    }
}

fn oslist_text(data: &Value) -> Option<String> {
    let cfg = config_of(data);
    for candidate in [
        data.get("oslist"),
        cfg.and_then(|c| c.get("oslist")),
        cfg.and_then(|c| c.get("os")),
        data.get("os"),
    ] {
        let raw = match candidate {
            None => continue,
            Some(Value::String(text)) if text.trim().is_empty() => continue,
            Some(other) => other,
        };
        return Some(match raw {
            Value::Array(items) => items.iter().map(py_string).collect::<Vec<_>>().join(","),
            other => py_string(other),
        });
    }
    None
}

fn platforms_for_depot_value(data: &Value) -> Vec<&'static str> {
    if !data.is_object() {
        return PLATFORMS.to_vec();
    }
    let Some(oslist) = oslist_text(data) else {
        let fallback = fallback_platforms(data);
        return if fallback.is_empty() {
            PLATFORMS.to_vec()
        } else {
            fallback
        };
    };
    let toks = tokens(&oslist);
    if toks.iter().any(|t| ALL_WORDS.contains(&t.as_str())) {
        return PLATFORMS.to_vec();
    }
    let mut found: Vec<&'static str> = Vec::new();
    for t in &toks {
        if let Some(platform) = platform_alias(t)
            && !found.contains(&platform)
        {
            found.push(platform);
        }
    }
    if !found.is_empty() {
        return ordered(&found);
    }
    if toks.iter().any(|t| DECK_WORDS.contains(&t.as_str())) {
        return vec!["linux"];
    }
    fallback_platforms(data)
}

/// Port of `normalize_platform` (`utils/depot_platforms.py:64`).
pub fn normalize_platform(platform: Value) -> Result<String, String> {
    let Value::String(text) = platform else {
        return Ok(String::new());
    };
    Ok(normalized_platform(&text).unwrap_or_default().to_string())
}

/// Port of `is_steamdeck_depot` (`utils/depot_platforms.py:117`).
pub fn is_steamdeck_depot(data: Value) -> Result<bool, String> {
    Ok(is_steamdeck_value(&data))
}

/// Port of `platforms_for_depot` (`utils/depot_platforms.py:158`).
pub fn platforms_for_depot(data: Value) -> Result<Value, String> {
    let found = platforms_for_depot_value(&data);
    Ok(serde_json::json!({"$tuple": found}))
}

/// Port of `depot_matches_platform` (`utils/depot_platforms.py:190`).
pub fn depot_matches_platform(data: Value, platform: String) -> Result<bool, String> {
    let Some(plat) = normalized_platform(&platform) else {
        return Ok(false);
    };
    let plats = platforms_for_depot_value(&data);
    Ok(plats == PLATFORMS.to_vec() || plats.contains(&plat))
}

/// Port of `is_shared_depot` (`utils/depot_platforms.py:199`).
pub fn is_shared_depot(data: Value) -> Result<bool, String> {
    Ok(platforms_for_depot_value(&data) == PLATFORMS.to_vec())
}
