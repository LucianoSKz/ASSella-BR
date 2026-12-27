//! The Rust port of `src/utils/yaml/tokens.py`.
//!
//! Return `Err` where the source throws or raises: the caller gets an error there too.

#![forbid(unsafe_code)]

use regex::Regex;
use serde_json::{Map, Value};

fn tuple_value(items: Vec<Value>) -> Value {
    Value::Object(Map::from_iter([(
        "$tuple".to_string(),
        Value::Array(items),
    )]))
}

fn char_offset(text: &str, byte_offset: usize) -> usize {
    text[..byte_offset].chars().count()
}

fn char_slice(text: &str, start: usize, end: usize) -> String {
    if start >= end {
        return String::new();
    }
    text.chars().skip(start).take(end - start).collect()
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

fn app_tokens_pattern() -> Result<Regex, String> {
    Regex::new(r"(?m)^[ \t]*(\d+[ \t]*:[^\r\n]*)").map_err(|error| error.to_string())
}

/// Port of `_get_app_tokens_section` (`src/utils/yaml/tokens.py:43`).
pub fn _get_app_tokens_section(content: String) -> Result<String, String> {
    let Some((_, content_start, section_end)) = section_bounds(&content, "AppTokens")? else {
        return Ok(String::new());
    };
    Ok(char_slice(&content, content_start, section_end))
}

/// Port of `_fix_app_tokens_indentation` (`src/utils/yaml/tokens.py:51`).
pub fn _fix_app_tokens_indentation(content: String) -> Result<Value, String> {
    let Some((_, content_start, section_end)) = section_bounds(&content, "AppTokens")? else {
        return Ok(tuple_value(vec![
            Value::String(content),
            Value::Bool(false),
        ]));
    };
    let section_content = char_slice(&content, content_start, section_end);
    let fixed_section = app_tokens_pattern()?
        .replace_all(&section_content, "  $1")
        .into_owned();
    if fixed_section != section_content {
        let chars: Vec<char> = content.chars().collect();
        let mut fixed_content: String = chars[..content_start].iter().collect();
        fixed_content.push_str(&fixed_section);
        fixed_content.extend(&chars[section_end..]);
        return Ok(tuple_value(vec![
            Value::String(fixed_content),
            Value::Bool(true),
        ]));
    }
    Ok(tuple_value(vec![
        Value::String(content),
        Value::Bool(false),
    ]))
}
