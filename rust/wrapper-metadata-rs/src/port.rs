//! The Rust port of `src/utils/wrapper_metadata.py`.
//!
//! Return `Err` where the source throws or raises: the caller gets an error there too.

#![forbid(unsafe_code)]

use serde_json::Value;
use std::path::PathBuf;

const WRAPPER_METADATA_FILENAME: &str = "accela_wrapper_metadata.json";

fn marker_path(value: &Value) -> Option<PathBuf> {
    let inner = value.get("$path")?;
    if let Some(text) = inner.as_str() {
        return Some(PathBuf::from(text));
    }
    let bytes = inner.get("$bytes")?.as_array()?;
    let bytes: Vec<u8> = bytes
        .iter()
        .filter_map(Value::as_u64)
        .map(|byte| byte as u8)
        .collect();
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStringExt;
        Some(PathBuf::from(std::ffi::OsString::from_vec(bytes)))
    }
    #[cfg(not(unix))]
    {
        Some(PathBuf::from(String::from_utf8_lossy(&bytes).into_owned()))
    }
}

fn py_isspace(c: char) -> bool {
    c.is_whitespace() || matches!(c as u32, 0x1c..=0x1f)
}

fn py_strip(text: &str) -> &str {
    text.trim_matches(py_isspace)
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
            if map.len() == 1 {
                if let Some(inner) = map.get("$int").and_then(Value::as_str) {
                    return inner.to_string();
                }
                if let Some(inner) = map.get("$float").and_then(Value::as_str) {
                    return inner.to_string();
                }
                if let Some(inner) = map.get("$tuple").and_then(Value::as_array) {
                    let items: Vec<String> = inner.iter().map(py_repr).collect();
                    if items.len() == 1 {
                        return format!("({},)", items[0]);
                    }
                    return format!("({})", items.join(", "));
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
            if map.len() == 1
                && let Some((key, _)) = map.iter().next()
            {
                return match key.as_str() {
                    "$int" => "int",
                    "$num" | "$float" => "float",
                    "$tuple" => "tuple",
                    "$set" => "set",
                    "$bytes" => "bytes",
                    "$path" => "PosixPath",
                    _ => "dict",
                };
            }
            "dict"
        }
    }
}

fn path_from_arg(game_directory: &Value) -> Result<PathBuf, String> {
    if let Some(path) = marker_path(game_directory) {
        return Ok(path);
    }
    match game_directory {
        Value::String(text) => Ok(PathBuf::from(text)),
        other => Err(format!(
            "TypeError: argument should be a str or an os.PathLike object where __fspath__ returns a str, not '{}'",
            py_type_name(other)
        )),
    }
}

// `Value.get("selected_dlcs", [])` followed by `isinstance(selected_dlcs, list)`.
fn selected_dlcs_from_payload(payload: &Value) -> Result<Vec<String>, String> {
    let Value::Object(map) = payload else {
        return Err(format!(
            "AttributeError: '{}' object has no attribute 'get'",
            py_type_name(payload)
        ));
    };
    let Some(Value::Array(items)) = map.get("selected_dlcs") else {
        return Ok(Vec::new());
    };
    let mut normalized = Vec::new();
    for item in items {
        let item_str = py_str(item);
        let trimmed = py_strip(&item_str);
        if trimmed.is_empty() || normalized.iter().any(|seen| seen == trimmed) {
            continue;
        }
        normalized.push(trimmed.to_string());
    }
    Ok(normalized)
}

fn os_error_errno(error: &std::io::Error) -> Option<i32> {
    error.raw_os_error()
}

fn oserror_encoded(code: i32, path: &str) -> String {
    let raw = std::io::Error::from_raw_os_error(code);
    let full = raw.to_string();
    let suffix = format!(" (os error {code})");
    let text = full.strip_suffix(&suffix).unwrap_or(&full).to_string();
    let message = format!("[Errno {code}] {text}: '{path}'");
    serde_json::json!({"$error": {
        "type": "OSError",
        "message": message,
        "args": [code, text],
        "filename": path,
    }})
    .to_string()
}

/// Port of `load_selected_dlcs` (`src/utils/wrapper_metadata.py:43`).
pub fn load_selected_dlcs(game_directory: Value) -> Result<Vec<String>, String> {
    let metadata_path = path_from_arg(&game_directory)?
        .join(".DepotDownloader")
        .join(WRAPPER_METADATA_FILENAME);
    let path_text = metadata_path.to_string_lossy().into_owned();
    match std::fs::metadata(&metadata_path) {
        Ok(_) => {}
        Err(error) => {
            // `Path.exists()` maps these errnos to False and raises on the rest.
            let ignored = matches!(os_error_errno(&error), Some(2 | 20 | 9 | 40));
            if ignored {
                return Ok(Vec::new());
            }
            return match os_error_errno(&error) {
                Some(code) => Err(oserror_encoded(code, &path_text)),
                None => Ok(Vec::new()),
            };
        }
    }
    let Ok(text) = std::fs::read_to_string(&metadata_path) else {
        return Ok(Vec::new());
    };
    let Ok(payload) = serde_json::from_str::<Value>(&text) else {
        return Ok(Vec::new());
    };
    selected_dlcs_from_payload(&payload)
}
