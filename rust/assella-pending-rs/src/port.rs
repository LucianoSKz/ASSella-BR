//! The Rust port of `src/utils/assella_pending.py` (pure section parsers).
//!
//! Return `Err` where the source throws or raises: the caller gets an error there too.

#![forbid(unsafe_code)]

use std::path::{Path, PathBuf};

use regex::Regex;
use serde_json::{Map, Value};

fn py_isspace(c: char) -> bool {
    c.is_whitespace() || ('\x1c'..='\x1f').contains(&c)
}

fn py_strip(text: &str) -> &str {
    text.trim_matches(py_isspace)
}

fn tuple_value(items: Vec<Value>) -> Value {
    Value::Object(Map::from_iter([(
        "$tuple".to_string(),
        Value::Array(items),
    )]))
}

fn marker_path(value: &Value) -> Option<Result<PathBuf, String>> {
    let inner = value.get("$path")?;
    if let Some(text) = inner.as_str() {
        return Some(Ok(PathBuf::from(text)));
    }
    let bytes = inner.get("$bytes")?.as_array()?;
    let mut out = Vec::with_capacity(bytes.len());
    for byte in bytes {
        match byte.as_u64() {
            Some(byte) if byte <= 0xff => out.push(byte as u8),
            _ => return Some(Err("TypeError: expected bytes".to_string())),
        }
    }
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStringExt;
        Some(Ok(PathBuf::from(std::ffi::OsString::from_vec(out))))
    }
    #[cfg(not(unix))]
    {
        Some(Ok(PathBuf::from(
            String::from_utf8_lossy(&out).into_owned(),
        )))
    }
}

fn oserror(code: i32, path_display: &str) -> String {
    let message = match code {
        2 => "No such file or directory",
        20 => "Not a directory",
        36 => "File name too long",
        40 => "Too many levels of symbolic links",
        13 => "Permission denied",
        _ => "Input/output error",
    };
    serde_json::json!({
        "$error": {
            "type": "OSError",
            "message": format!("[Errno {code}] {message}: '{path_display}'"),
            "args": [code, message],
            "filename": path_display,
        }
    })
    .to_string()
}

fn display_path(path: &Path) -> String {
    path.to_string_lossy().into_owned()
}

// Python `bytes.decode("utf-8", errors="ignore")`: invalid sequences are dropped.
fn decode_utf8_ignore(raw: &[u8]) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut rest = raw;
    loop {
        match std::str::from_utf8(rest) {
            Ok(text) => {
                out.push_str(text);
                break;
            }
            Err(error) => {
                let valid = error.valid_up_to();
                if let Ok(text) = std::str::from_utf8(&rest[..valid]) {
                    out.push_str(text);
                }
                match error.error_len() {
                    Some(bad) => rest = &rest[valid + bad..],
                    None => break,
                }
            }
        }
    }
    out
}

// `cfg_path.read_text(encoding="utf-8", errors="ignore")`: `None` when the
// argument is not a path or the file cannot be read.
fn read_path_text(value: &Value) -> Option<String> {
    let path = marker_path(value)?.ok()?;
    let raw = std::fs::read(&path).ok()?;
    Some(decode_utf8_ignore(&raw))
}

// `str.splitlines()`: no trailing empty line; Unicode line breaks included.
fn py_splitlines(text: &str) -> Vec<String> {
    let chars: Vec<char> = text.chars().collect();
    let mut lines = Vec::new();
    let mut start = 0;
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        let is_break = matches!(
            c,
            '\n' | '\r'
                | '\x0b'
                | '\x0c'
                | '\x1c'
                | '\x1d'
                | '\x1e'
                | '\u{85}'
                | '\u{2028}'
                | '\u{2029}'
        );
        if is_break {
            lines.push(chars[start..i].iter().collect());
            i += if c == '\r' && i + 1 < chars.len() && chars[i + 1] == '\n' {
                2
            } else {
                1
            };
            start = i;
        } else {
            i += 1;
        }
    }
    if start < chars.len() {
        lines.push(chars[start..].iter().collect());
    }
    lines
}

fn char_offset(text: &str, byte_offset: usize) -> usize {
    text[..byte_offset].chars().count()
}

fn section_bounds(
    content: &str,
    section_name: &str,
) -> Result<Option<(usize, usize, usize)>, String> {
    let pattern = format!(
        r#"(?m)^['"]?{}['"]?[ \t]*:[ \t]*(?:\[[ \t]*\]|\{{[ \t]*\}})?[ \t]*(?:#[^\r\n]*)?\r?$"#,
        regex::escape(section_name)
    );
    let header_pattern = Regex::new(&pattern).map_err(|error| error.to_string())?;
    let Some(matched) = header_pattern.find(content) else {
        return Ok(None);
    };
    let chars: Vec<char> = content.chars().collect();
    let header_start = char_offset(content, matched.start());
    let mut content_start = char_offset(content, matched.end());
    if content_start < chars.len() && chars[content_start] == '\r' {
        content_start += 1;
    }
    if content_start < chars.len() && chars[content_start] == '\n' {
        content_start += 1;
    }
    let after_section: String = chars[content_start..].iter().collect();
    let top_level_pattern =
        Regex::new(r#"(?m)^['"]?[A-Za-z0-9_]+['"]?[ \t]*:"#).map_err(|error| error.to_string())?;
    let section_end = match top_level_pattern.find(&after_section) {
        Some(next) => content_start + char_offset(&after_section, next.start()),
        None => chars.len(),
    };
    let section_end = if section_end <= content_start {
        content_start
    } else {
        section_end
    };
    Ok(Some((header_start, content_start, section_end)))
}

fn char_slice(text: &str, start: usize, end: usize) -> String {
    if start >= end {
        return String::new();
    }
    text.chars().skip(start).take(end - start).collect()
}

fn app_line_re() -> Result<Regex, String> {
    Regex::new(r"^[ \t]*-[ \t]*([0-9]+)(?:[ \t]*#[ \t]*(.*))?").map_err(|error| error.to_string())
}

fn title_line_re() -> Result<Regex, String> {
    Regex::new(r#"^[ \t]*([0-9]+)[ \t]*:[ \t]*["']?([^"'#\r\n]+)["']?"#)
        .map_err(|error| error.to_string())
}

fn dlc_line_re() -> Result<Regex, String> {
    Regex::new(r"^[ \t]+([0-9]+)[ \t]*:[ \t]*(\S.*)$").map_err(|error| error.to_string())
}

fn py_type_name(value: &Value) -> &'static str {
    match value {
        Value::Null => "NoneType",
        Value::Bool(_) => "bool",
        Value::Number(number) if number.is_f64() => "float",
        Value::Number(_) => "int",
        Value::String(_) => "str",
        Value::Array(_) => "list",
        Value::Object(map) => match map.keys().next().map(String::as_str) {
            Some("$path") if map.len() == 1 => "PosixPath",
            Some("$set") => "set",
            Some("$tuple") => "tuple",
            Some("$dict") => "dict",
            Some("$bytes") => "bytes",
            Some("$int" | "$float" | "$num") => "int",
            _ => "dict",
        },
    }
}

fn attr_error(value: &Value, attr: &str) -> String {
    serde_json::json!({
        "$error": {
            "type": "AttributeError",
            "message": format!("'{}' object has no attribute '{attr}'", py_type_name(value)),
        }
    })
    .to_string()
}

// `cfg_path.exists()`: non-paths raise `AttributeError`; stat errors other
// than the ones `Path.exists()` swallows (ENOENT/ENOTDIR/EBADF/ELOOP) raise `OSError`.
fn cfg_exists(value: &Value) -> Result<bool, String> {
    let Some(path) = marker_path(value) else {
        return Err(attr_error(value, "exists"));
    };
    let path = path?;
    match std::fs::metadata(&path) {
        Ok(_) => Ok(true),
        Err(error) => match error.raw_os_error() {
            Some(2 | 20 | 9 | 40) => Ok(false),
            Some(code) => Err(oserror(code, &display_path(&path))),
            None => Ok(false),
        },
    }
}

/// Port of `_extract_additional_apps_with_metadata` (`src/utils/assella_pending.py:24`).
pub fn _extract_additional_apps_with_metadata(cfg_path: Value) -> Result<Value, String> {
    let mut appids: Vec<Value> = Vec::new();
    let mut inline_comments = Map::new();
    let mut game_titles = Map::new();

    if !cfg_exists(&cfg_path)? {
        return Ok(tuple_value(vec![
            Value::Array(appids),
            Value::Object(inline_comments),
            Value::Object(game_titles),
        ]));
    }

    let Some(content) = read_path_text(&cfg_path) else {
        return Ok(tuple_value(vec![
            Value::Array(appids),
            Value::Object(inline_comments),
            Value::Object(game_titles),
        ]));
    };

    if let Some((_, start, end)) = section_bounds(&content, "AdditionalApps")? {
        let sec = char_slice(&content, start, end);
        let pattern = app_line_re()?;
        for line in py_splitlines(&sec) {
            if let Some(caps) = pattern.captures(&line) {
                let aid = py_strip(caps.get(1).map(|m| m.as_str()).unwrap_or("")).to_string();
                let comment = py_strip(caps.get(2).map(|m| m.as_str()).unwrap_or("")).to_string();
                appids.push(Value::String(aid.clone()));
                if !comment.is_empty() {
                    inline_comments.insert(aid, Value::String(comment));
                }
            }
        }
    }

    if let Some((_, gt_start, gt_end)) = section_bounds(&content, "GameTitles")? {
        let gt_sec = char_slice(&content, gt_start, gt_end);
        let pattern = title_line_re()?;
        for line in py_splitlines(&gt_sec) {
            if let Some(caps) = pattern.captures(&line) {
                let aid = py_strip(caps.get(1).map(|m| m.as_str()).unwrap_or("")).to_string();
                let title = py_strip(caps.get(2).map(|m| m.as_str()).unwrap_or("")).to_string();
                if !title.is_empty() {
                    game_titles.insert(aid, Value::String(title));
                }
            }
        }
    }

    Ok(tuple_value(vec![
        Value::Array(appids),
        Value::Object(inline_comments),
        Value::Object(game_titles),
    ]))
}

/// Port of `_extract_dlc_data_appids` (`src/utils/assella_pending.py:75`).
pub fn _extract_dlc_data_appids(cfg_path: Value) -> Result<Value, String> {
    let Some(content) = read_path_text(&cfg_path) else {
        return Ok(Value::Object(Map::from_iter([(
            "$set".to_string(),
            Value::Array(vec![]),
        )])));
    };
    let mut result: Vec<Value> = Vec::new();
    let mut seen: Vec<String> = Vec::new();
    if let Some((_, start, end)) = section_bounds(&content, "DlcData")? {
        let pattern = dlc_line_re()?;
        for line in py_splitlines(&char_slice(&content, start, end)) {
            if let Some(caps) = pattern.captures(&line) {
                let aid = caps.get(1).map(|m| m.as_str()).unwrap_or("").to_string();
                if !seen.contains(&aid) {
                    seen.push(aid.clone());
                    result.push(Value::String(aid));
                }
            }
        }
    }
    Ok(Value::Object(Map::from_iter([(
        "$set".to_string(),
        Value::Array(result),
    )])))
}
