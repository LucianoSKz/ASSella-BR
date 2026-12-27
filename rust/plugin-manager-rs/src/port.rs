//! The Rust port of `src/utils/plugin_manager.py` (pure helpers).
//!
//! Return `Err` where the source throws or raises: the caller gets an error there too.

#![forbid(unsafe_code)]

use regex::Regex;
use serde_json::Value;
use std::path::Path;
use std::sync::OnceLock;

const MARKERS: &[&str] = &[
    "$bytes",
    "$object",
    "$utf16",
    "$codepoints",
    "$dict",
    "$tuple",
    "$set",
    "$path",
    "$int",
    "$num",
    "$float",
    "$repr",
];

fn katamari_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    // INFALLIBLE: fixed pattern with no user input.
    RE.get_or_init(|| {
        Regex::new(r#"(?s)KATAMARI\.plugins(?:\.(\w+)|\[\s*["'](\w+)["']\s*\])\s*=\s*\{(.*?)\}"#)
            .expect("katamari regex")
    })
}

fn role_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    // INFALLIBLE: fixed pattern with no user input.
    RE.get_or_init(|| Regex::new(r#"\brole\s*=\s*["']([\w\-]+)["']"#).expect("role regex"))
}

fn hook_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    // INFALLIBLE: fixed pattern with no user input.
    RE.get_or_init(|| {
        Regex::new(r"GetPackage|GetManifestRequestCode|GetMRC\b|GetBinary").expect("hook regex")
    })
}

fn version_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    // INFALLIBLE: fixed pattern with no user input.
    RE.get_or_init(|| {
        Regex::new(r#"(?i)\bVERSION\s*=\s*(?:\w+\.VERSION\s+or\s+)?["']([^"']+)["']"#)
            .expect("version regex")
    })
}

fn sem_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    // INFALLIBLE: fixed pattern with no user input.
    RE.get_or_init(|| {
        Regex::new(r"(\d+\.\d+(?:\.\d+)?(?:[a-zA-Z0-9_\.\-]+)?)").expect("semver regex")
    })
}

fn header_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    // INFALLIBLE: fixed pattern with no user input.
    RE.get_or_init(|| {
        Regex::new(r"(?mi)^--\s*[\w\.\-]+\.lua\s*\((v?\d+(?:\.\d+)*(?:[a-zA-Z0-9_\.\-]+)?)")
            .expect("header regex")
    })
}

fn ver_line_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    // INFALLIBLE: fixed pattern with no user input.
    RE.get_or_init(|| {
        Regex::new(
            r"(?mi)^--\s*(?:version|ver|v)\s*[:=]?\s*v?(\d+\.\d+(?:\.\d+)*(?:[a-zA-Z0-9_\.\-]+)?)",
        )
        .expect("ver line regex")
    })
}

fn name_line_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    // INFALLIBLE: fixed pattern with no user input.
    RE.get_or_init(|| {
        Regex::new(r"(?mi)^--\s*[\w\.\-]+\.lua\s+v?(\d+\.\d+(?:\.\d+)*(?:[a-zA-Z0-9_\.\-]+)?)")
            .expect("name line regex")
    })
}

fn decode_utf8_ignore(mut bytes: &[u8]) -> String {
    let mut out = String::new();
    loop {
        match std::str::from_utf8(bytes) {
            Ok(valid) => {
                out.push_str(valid);
                return out;
            }
            Err(err) => {
                let valid = err.valid_up_to();
                // INFALLIBLE: `valid_up_to` is a valid UTF-8 boundary by contract.
                out.push_str(std::str::from_utf8(&bytes[..valid]).unwrap_or(""));
                let skip = err.error_len().unwrap_or(bytes.len() - valid);
                bytes = &bytes[valid + skip..];
            }
        }
    }
}

fn bytes_marker(value: &Value) -> Option<Vec<u8>> {
    let map = value.as_object()?;
    let items = map.get("$bytes")?.as_array()?;
    Some(
        items
            .iter()
            .filter_map(|b| b.as_u64().map(|n| n as u8))
            .collect(),
    )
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
            if map.len() == 1
                && let Some((key, inner)) = map.iter().next()
            {
                match key.as_str() {
                    "$path" => {
                        if let Some(s) = inner.as_str() {
                            return s.to_string();
                        }
                        if let Some(bytes) = bytes_marker(inner) {
                            return decode_utf8_ignore(&bytes);
                        }
                    }
                    "$bytes" => {
                        if let Some(bytes) = bytes_marker(value) {
                            return decode_utf8_ignore(&bytes);
                        }
                    }
                    _ => {}
                }
            }
            let mut parts = Vec::new();
            for (k, v) in map {
                parts.push(format!("'{}': {}", k, py_repr(v)));
            }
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

fn is_path_marker(value: &Value) -> bool {
    matches!(value, Value::Object(map) if map.len() == 1 && map.contains_key("$path"))
}

fn path_text(value: &Value) -> Option<String> {
    let inner = value.as_object()?.get("$path")?;
    if let Some(s) = inner.as_str() {
        return Some(s.to_string());
    }
    bytes_marker(inner).map(|bytes| decode_utf8_ignore(&bytes))
}

fn read_path_text(value: &Value) -> String {
    let Some(text) = path_text(value) else {
        return String::new();
    };
    let path = Path::new(&text);
    if !path.is_file() {
        return String::new();
    }
    match std::fs::read(path) {
        Ok(bytes) => decode_utf8_ignore(&bytes),
        Err(_) => String::new(),
    }
}

fn content_text(value: &Value) -> String {
    if is_path_marker(value) {
        return read_path_text(value);
    }
    if let Some(bytes) = bytes_marker(value) {
        return decode_utf8_ignore(&bytes);
    }
    if value.is_object() {
        return py_str(value);
    }
    py_str(value)
}

fn extract_version_from_text(content: &str) -> Option<String> {
    if let Some(m) = version_re().captures(content) {
        let group = m.get(1).map_or("", |g| g.as_str());
        if let Some(sem) = sem_re().captures(group) {
            return sem.get(1).map(|g| g.as_str().to_string());
        }
    }
    for re in [header_re(), ver_line_re(), name_line_re()] {
        if let Some(caps) = re.captures(content) {
            let raw = caps.get(1).map_or("", |g| g.as_str());
            let stripped = raw.trim_start_matches('v');
            return Some(stripped.to_string());
        }
    }
    None
}

/// Port of `read_plugin_meta` (`src/utils/plugin_manager.py:637`).
pub fn read_plugin_meta(content_or_path: Value) -> Result<Value, String> {
    let content = content_text(&content_or_path);
    let version = extract_version_from_text(&content);
    let filtered: String = content
        .split('\n')
        .filter(|line| !line.trim_start().starts_with("--"))
        .collect::<Vec<_>>()
        .join("\n");
    let mut id: Option<String> = None;
    let mut role: Option<String> = None;
    if let Some(m) = katamari_re().captures(&filtered) {
        id = m
            .get(1)
            .or_else(|| m.get(2))
            .map(|g| g.as_str().to_string());
        let body = m.get(3).map_or("", |g| g.as_str());
        if let Some(r) = role_re().captures(body) {
            role = r.get(1).map(|g| g.as_str().to_string());
        }
    }
    if role.is_none() && !filtered.is_empty() {
        if hook_re().is_match(&filtered) {
            role = Some("download-interceptor".to_string());
        } else if filtered.contains("GetAppOwnershipTicket") {
            role = Some("ticket-splicer".to_string());
        }
    }
    let _ = MARKERS;
    let mut out = serde_json::Map::new();
    out.insert("id".to_string(), id.map_or(Value::Null, Value::String));
    out.insert("role".to_string(), role.map_or(Value::Null, Value::String));
    out.insert(
        "version".to_string(),
        version.map_or(Value::Null, Value::String),
    );
    Ok(Value::Object(out))
}

/// Port of `extract_plugin_version` (`src/utils/plugin_manager.py:729`).
pub fn extract_plugin_version(content_or_path: Value) -> Result<Option<String>, String> {
    let content = if is_path_marker(&content_or_path) {
        let Some(text) = path_text(&content_or_path) else {
            return Ok(None);
        };
        let path = Path::new(&text);
        if !path.is_file() {
            return Ok(None);
        }
        match std::fs::read(path) {
            Ok(bytes) => decode_utf8_ignore(&bytes),
            Err(_) => String::new(),
        }
    } else {
        content_text(&content_or_path)
    };
    Ok(extract_version_from_text(&content))
}
