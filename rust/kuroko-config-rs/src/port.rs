//! The Rust port of `src/utils/kuroko/config.py`.
//!
//! Return `Err` where the source throws or raises: the caller gets an error there too.

#![forbid(unsafe_code)]

use regex::Regex;
use serde_json::Value;

fn py_isspace(c: char) -> bool {
    c.is_whitespace() || matches!(c as u32, 0x1c..=0x1f)
}

fn py_strip(text: &str) -> &str {
    text.trim_matches(py_isspace)
}

// Python `str.splitlines(keepends=True)`.
fn split_lines_keepends(text: &str) -> Vec<String> {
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
            let end = if c == '\r' && i + 1 < chars.len() && chars[i + 1] == '\n' {
                i + 2
            } else {
                i + 1
            };
            lines.push(chars[start..end].iter().collect());
            i = end;
            start = end;
        } else {
            i += 1;
        }
    }
    if start < chars.len() {
        lines.push(chars[start..].iter().collect());
    }
    lines
}

// Text-mode `readlines()`: universal newlines, then split on `\n` keeping ends.
fn read_text_lines(text: &str) -> Vec<String> {
    let mut normalized = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\r' {
            if chars.peek() == Some(&'\n') {
                chars.next();
            }
            normalized.push('\n');
        } else {
            normalized.push(c);
        }
    }
    let mut lines = Vec::new();
    let mut start = 0;
    for (idx, c) in normalized.char_indices() {
        if c == '\n' {
            lines.push(normalized[start..idx + 1].to_string());
            start = idx + 1;
        }
    }
    if start < normalized.len() {
        lines.push(normalized[start..].to_string());
    }
    lines
}

fn file_lines(path: &str) -> Option<Vec<String>> {
    let metadata = std::fs::metadata(path).ok()?;
    if !metadata.is_file() {
        return None;
    }
    let bytes = std::fs::read(path).ok()?;
    let text = String::from_utf8_lossy(&bytes);
    Some(read_text_lines(&text))
}

fn py_str(value: &Value) -> String {
    match value {
        Value::String(s) => s.clone(),
        Value::Bool(true) => "True".to_string(),
        Value::Bool(false) => "False".to_string(),
        Value::Null => "None".to_string(),
        Value::Number(n) => n.to_string(),
        Value::Object(map) => {
            if let Some(Value::String(text)) = map.get("$int") {
                return text.clone();
            }
            if let Some(Value::String(text)) = map.get("$float") {
                return text.clone();
            }
            if let Some(Value::String(text)) = map.get("$num") {
                return text.clone();
            }
            value.to_string()
        }
        other => other.to_string(),
    }
}

fn strip_directive_pattern() -> Result<Regex, String> {
    Regex::new(r"(?i)^[\s\x1c-\x1f]*(postup|predown|postdown|preup|saveconfig)[\s\x1c-\x1f]*=")
        .map_err(|error| error.to_string())
}

/// Port of `assemble_kuroko_config` (`src/utils/kuroko/config.py:211`).
///
/// `port` defaults to `1080` in the source.
///
/// `host` defaults to `"127.0.0.1"` in the source.
pub fn assemble_kuroko_config(
    config_text_or_path: String,
    port: Option<Value>,
    host: String,
) -> Result<String, String> {
    let port = port.unwrap_or_else(|| Value::Number(1080.into()));
    let directive = strip_directive_pattern()?;
    let lines = match file_lines(&config_text_or_path) {
        Some(lines) => lines,
        None => split_lines_keepends(&config_text_or_path),
    };
    let mut cleaned_lines: Vec<String> = Vec::new();
    let mut skip_section = false;
    for line in lines {
        let stripped = py_strip(&line);
        if stripped.starts_with('[') && stripped.ends_with(']') {
            let section_name = py_strip(&stripped[1..stripped.len() - 1]).to_lowercase();
            if section_name == "socks5" || section_name == "http" {
                skip_section = true;
                continue;
            }
            skip_section = false;
        }
        if skip_section {
            continue;
        }
        if directive.is_match(stripped) {
            continue;
        }
        cleaned_lines.push(line);
    }
    let joined = cleaned_lines.join("\n");
    let base_config = py_strip(&joined);
    let port_text = py_str(&port);
    let socks_block = format!("\n\n[Socks5]\nBindAddress = {host}:{port_text}\n");
    Ok(format!("{base_config}{socks_block}"))
}
