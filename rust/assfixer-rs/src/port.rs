//! The Rust port of `src/utils/assfixer.py` (pure helpers).
//!
//! Return `Err` where the source throws or raises: the caller gets an error there too.

#![forbid(unsafe_code)]

use regex::Regex;
use serde_json::{Map, Value};
use std::collections::HashSet;
use std::sync::OnceLock;

const TYPE_SCALAR: &str = "scalar";
const TYPE_LIST: &str = "list";
const TYPE_MAP: &str = "map";
const TYPE_MAP_OF_LISTS: &str = "map_of_lists";
const TYPE_SUBMAP: &str = "submap";
const TYPE_UNKNOWN: &str = "unknown";
const IDLE_STATUS_KEY: &str = "IdleStatus";
const KNOWN_PLUGIN_KEYS: &[(&str, &str)] = &[
    ("AdditionalDepots", TYPE_LIST),
    ("DecryptionKeys", TYPE_MAP),
];
const NUMERIC_VALUE_MAP_KEYS: &[&str] = &[
    "AppTokens",
    "FakeAppIds",
    "SubscriptionTimestamps",
    "ManifestIds",
    "DlcData",
];

fn re(pattern: &str) -> Regex {
    // INFALLIBLE: fixed pattern with no user input.
    Regex::new(pattern).expect("fixed regex")
}

fn template_yaml_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| re(r#"(?s)R"\((.+?)\)""#))
}

fn title_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| re(r"[^\x20-\x7E]"))
}

fn key_line_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| re(r"^([A-Za-z][A-Za-z0-9_]*)"))
}

fn generic_comment_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| re(r"^(App\s*\d+|unknown|untitled|placeholder)$"))
}

fn py_isspace(c: char) -> bool {
    c.is_whitespace() || ('\u{1c}'..='\u{1f}').contains(&c)
}

fn py_strip(text: &str) -> &str {
    text.trim_matches(py_isspace)
}

fn py_splitlines(text: &str) -> Vec<&str> {
    let mut lines: Vec<&str> = Vec::new();
    if text.is_empty() {
        return lines;
    }
    let chars: Vec<(usize, char)> = text.char_indices().collect();
    let mut start_byte = 0usize;
    let mut index = 0usize;
    while index < chars.len() {
        let (byte_index, ch) = chars[index];
        let is_separator = matches!(
            ch,
            '\n' | '\r'
                | '\u{0b}'
                | '\u{0c}'
                | '\u{1c}'
                | '\u{1d}'
                | '\u{1e}'
                | '\u{85}'
                | '\u{2028}'
                | '\u{2029}'
        );
        if is_separator {
            lines.push(&text[start_byte..byte_index]);
            if ch == '\r' && index + 1 < chars.len() && chars[index + 1].1 == '\n' {
                index += 1;
            }
            start_byte = if index + 1 < chars.len() {
                chars[index + 1].0
            } else {
                text.len()
            };
        }
        index += 1;
    }
    if start_byte < text.len() {
        lines.push(&text[start_byte..]);
    }
    lines
}

fn py_rstrip_line(line: &str) -> &str {
    line.trim_end_matches(|c: char| c == ' ' || c == '\t' || py_isspace(c))
}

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

fn py_truthy(value: &Value) -> bool {
    match value {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().map(|f| f != 0.0).unwrap_or(true),
        Value::String(s) => !s.is_empty(),
        Value::Array(items) => !items.is_empty(),
        Value::Object(map) => !map.is_empty(),
    }
}

/// `v.val` when the value is a `ConfigEntry` instance (`{"$object": "ConfigEntry", "attrs": {...}}`).
fn config_entry_val(value: &Value) -> Option<String> {
    let Value::Object(map) = value else {
        return None;
    };
    if map.get("$object").and_then(Value::as_str) != Some("ConfigEntry") {
        return None;
    }
    let Value::Object(attrs) = map.get("attrs")? else {
        return None;
    };
    attrs.get("val").and_then(Value::as_str).map(str::to_string)
}

fn value_str(value: &Value) -> String {
    if let Some(val) = config_entry_val(value) {
        return val;
    }
    match value {
        Value::String(s) => s.clone(),
        Value::Object(map) => {
            if let Some(inner) = map.get("$int").and_then(Value::as_str) {
                return inner.to_string();
            }
            if let Some(inner) = map.get("$num").and_then(Value::as_str) {
                return inner.to_string();
            }
            if let Some(inner) = map.get("$float").and_then(Value::as_str) {
                return inner.to_string();
            }
            py_repr(value)
        }
        other => py_repr(other),
    }
}

/// Port of `extract_template_yaml` (`src/utils/assfixer.py:105`).
pub fn extract_template_yaml(raw_text: String) -> Result<String, String> {
    if raw_text.is_empty() {
        return Ok(String::new());
    }
    if let Some(caps) = template_yaml_re().captures(&raw_text) {
        return Ok(caps
            .get(1)
            .map_or(String::new(), |m| m.as_str().to_string()));
    }
    Ok(raw_text)
}

/// Port of `sanitize_title` (`src/utils/assfixer.py:192`).
pub fn sanitize_title(s: String) -> Result<String, String> {
    let mut s = title_re().replace_all(&s, "").into_owned();
    s = py_strip(&s).to_string();
    s = s.trim_matches(|c| c == '"' || c == '\'').to_string();
    if s.is_empty() {
        return Ok("\"\"".to_string());
    }
    let needs_quotes = s
        .chars()
        .any(|c| matches!(c, ':' | '#' | '"' | '\'' | '[' | ']' | '{' | '}'));
    if needs_quotes {
        let escaped = s.replace('"', "\\\"");
        return Ok(format!("\"{escaped}\""));
    }
    Ok(s)
}

fn is_inline_empty_container(value: &str) -> bool {
    matches!(py_strip(value), "{}" | "[]")
}

fn infer_block_type(lines: &[&str], start: usize, end: usize) -> &'static str {
    let child = py_strip(py_strip(lines[start]).trim_start_matches('#'));
    if child.starts_with("- ") || child == "-" {
        return TYPE_LIST;
    }
    if !key_line_re().is_match(child) {
        return TYPE_UNKNOWN;
    }
    let mut k = start + 1;
    while k < end && (py_strip(lines[k]).is_empty() || py_strip(lines[k]).starts_with('#')) {
        k += 1;
    }
    if k < end && (lines[k].starts_with(' ') || lines[k].starts_with('\t')) {
        let grandchild = py_strip(py_strip(lines[k]).trim_start_matches('#'));
        if grandchild.starts_with("- ") || grandchild == "-" {
            return TYPE_MAP_OF_LISTS;
        }
    }
    TYPE_MAP
}

fn parse_commented_examples(raw_hpp: &str) -> Map<String, Value> {
    let mut inferred = Map::new();
    let lines = py_splitlines(raw_hpp);
    let mut i = 0usize;
    while i < lines.len() {
        let trimmed = py_strip(lines[i]);
        let stem = trimmed.strip_prefix('#').unwrap_or("");
        let stem = py_strip(stem);
        let is_key = stem.find(':').is_some_and(|pos| {
            let head = &stem[..pos];
            !head.is_empty()
                && head.starts_with(|c: char| c.is_ascii_alphabetic())
                && head.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
        });
        if !is_key || !trimmed.starts_with('#') {
            i += 1;
            continue;
        }
        let key_end = stem.find(':').unwrap_or(0);
        let key = &stem[..key_end];
        let after = py_strip(&stem[key_end + 1..]);
        if !after.is_empty() {
            i += 1;
            continue;
        }
        let mut j = i + 1;
        while j < lines.len() && (py_strip(lines[j]).is_empty() || py_strip(lines[j]) == "#") {
            j += 1;
        }
        if j < lines.len() {
            let kind = infer_block_type(&lines, j, lines.len());
            inferred.insert(key.to_string(), Value::String(kind.to_string()));
        }
        i += 1;
    }
    inferred
}

fn parse_key_value(line: &str) -> Option<(String, String)> {
    let head = key_line_re().captures(line)?;
    let key = head.get(1)?.as_str().to_string();
    let rest = &line[key.len()..];
    if !rest.starts_with(':') {
        return None;
    }
    Some((key, py_strip(&rest[1..]).to_string()))
}

/// Port of `infer_key_types` (`src/utils/assfixer.py:375`).
pub fn infer_key_types(raw_hpp: String) -> Result<Value, String> {
    let comment_hints = parse_commented_examples(&raw_hpp);
    let template_yaml = extract_template_yaml(raw_hpp)?;
    let mut key_types = Map::new();
    let lines = py_splitlines(&template_yaml);
    let n = lines.len();
    let mut i = 0usize;
    while i < n {
        let line = lines[i];
        let stripped = py_strip(line);
        if stripped.is_empty() || stripped.starts_with('#') {
            i += 1;
            continue;
        }
        let Some((key, value)) = parse_key_value(line) else {
            i += 1;
            continue;
        };
        if !value.is_empty() && !value.starts_with('#') && !is_inline_empty_container(&value) {
            key_types.insert(key, Value::String(TYPE_SCALAR.to_string()));
            i += 1;
            continue;
        }
        let mut j = i + 1;
        while j < n && (py_strip(lines[j]).is_empty() || py_strip(lines[j]).starts_with('#')) {
            j += 1;
        }
        let kind = if j < n && lines[j].starts_with("  ") {
            infer_block_type(&lines, j, n)
        } else {
            comment_hints
                .get(&key)
                .and_then(Value::as_str)
                .unwrap_or(TYPE_UNKNOWN)
        };
        key_types.insert(key, Value::String(kind.to_string()));
        i += 1;
    }
    for (key, kind) in KNOWN_PLUGIN_KEYS {
        key_types.insert((*key).to_string(), Value::String((*kind).to_string()));
    }
    Ok(Value::Object(key_types))
}

fn dedup_key(item: &Value) -> String {
    let text = value_str(item);
    let head = text.split('#').next().unwrap_or("");
    py_strip(head).to_string()
}

/// Port of `dedup_list` (`src/utils/assfixer.py:797`).
pub fn dedup_list(items: Value) -> Result<Value, String> {
    let items: Vec<Value> = match items {
        Value::Array(items) => items,
        Value::String(text) => text.chars().map(|c| Value::String(c.to_string())).collect(),
        Value::Object(map) => map.keys().map(|k| Value::String(k.clone())).collect(),
        other => {
            return Err(format!(
                "TypeError: '{}' object is not iterable",
                py_type_name(&other)
            ));
        }
    };
    let mut order: Vec<String> = Vec::new();
    let mut seen: Vec<(String, Value, String)> = Vec::new();
    for entry in items {
        let text = value_str(&entry);
        let parts: Vec<&str> = text.split_whitespace().collect();
        if parts.is_empty() {
            continue;
        }
        let num = parts[0].to_string();
        if !order.contains(&num) {
            order.push(num.clone());
            seen.push((num, entry, text));
        } else if let Some(slot) = seen.iter_mut().find(|(key, _, _)| *key == num) {
            let prev_val = value_str(&slot.1);
            let val = text.clone();
            let _ = &prev_val;
            if val.contains('#') && !prev_val.contains('#') {
                slot.1 = entry;
                slot.2 = val;
            }
        }
    }
    let mut out = Vec::new();
    for key in order {
        if let Some(slot) = seen.iter().find(|(k, _, _)| *k == key) {
            out.push(slot.1.clone());
        }
    }
    Ok(Value::Array(out))
}

/// Port of `dedup_map` (`src/utils/assfixer.py:815`).
pub fn dedup_map(mapping: Value) -> Result<Value, String> {
    match mapping {
        Value::Object(map) => Ok(Value::Object(map)),
        Value::Array(items) => {
            let mut out = Map::new();
            for (index, item) in items.iter().enumerate() {
                match item {
                    Value::Array(pair) if pair.len() == 2 => {
                        out.insert(py_str(&pair[0]), pair[1].clone());
                    }
                    _ => {
                        let len = match item {
                            Value::String(s) => s.chars().count(),
                            Value::Array(a) => a.len(),
                            Value::Object(o) => o.len(),
                            _ => 0,
                        };
                        if len == 0 {
                            return Err(format!(
                                "TypeError: cannot convert dictionary update sequence element #{index} to a sequence"
                            ));
                        }
                        return Err(format!(
                            "ValueError: dictionary update sequence element #{index} has length {len}; 2 is required"
                        ));
                    }
                }
            }
            Ok(Value::Object(out))
        }
        Value::String(text) => {
            let len = text.chars().count();
            Err(format!(
                "ValueError: dictionary update sequence element #0 has length {len}; 2 is required"
            ))
        }
        other => Err(format!(
            "TypeError: '{}' object is not iterable",
            py_type_name(&other)
        )),
    }
}

/// Port of `is_generic_or_missing_comment` (`src/utils/assfixer.py:886`).
pub fn is_generic_or_missing_comment(raw_value: String) -> Result<bool, String> {
    let Some((_, rest)) = raw_value.split_once('#') else {
        return Ok(true);
    };
    let comment = py_strip(rest);
    if comment.is_empty() {
        return Ok(true);
    }
    Ok(generic_comment_re().is_match(comment))
}

fn render_list(items: &[Value], indent: &str) -> String {
    let deduped = dedup_list(Value::Array(items.to_vec())).unwrap_or(Value::Array(Vec::new()));
    let items = deduped.as_array().cloned().unwrap_or_default();
    items
        .iter()
        .map(|entry| format!("{indent}- {}", value_str(entry)))
        .collect::<Vec<_>>()
        .join("\n")
}

fn render_map(mapping: &Value, indent: &str) -> String {
    let deduped = dedup_map(mapping.clone()).unwrap_or_else(|_| Value::Object(Map::new()));
    let Value::Object(entries) = deduped else {
        return String::new();
    };
    let mut out: Vec<String> = Vec::new();
    for (k, v) in entries {
        if let Some(val) = config_entry_val(&v) {
            out.push(format!("{indent}{k}: {val}"));
            continue;
        }
        match &v {
            Value::Array(items) => {
                out.push(format!("{indent}{k}:"));
                for sub in items {
                    out.push(format!("{indent}  - {}", value_str(sub)));
                }
            }
            Value::Object(sub) if sub.is_empty() => {}
            Value::Object(sub) => {
                out.push(format!("{indent}{k}:"));
                out.push(render_map(
                    &Value::Object(sub.clone()),
                    &format!("{indent}  "),
                ));
            }
            Value::Null => {}
            other => {
                out.push(format!("{indent}{k}: {}", value_str(other)));
            }
        }
    }
    out.join("\n")
}

fn render_submap(submap: &Value, indent: &str) -> String {
    let Value::Object(entries) = submap else {
        return String::new();
    };
    entries
        .iter()
        .map(|(k, v)| format!("{indent}{k}: {}", value_str(v)))
        .collect::<Vec<_>>()
        .join("\n")
}

fn render_block_with_template_notes(
    lines: &[&str],
    start: usize,
    end: usize,
    mapping: &Value,
) -> String {
    let mut out: Vec<String> = Vec::new();
    let mut i = start;
    while i < end {
        let line = lines[i];
        if py_strip(line).starts_with('#') {
            out.push(py_rstrip_line(line).to_string());
            i += 1;
            continue;
        }
        if line.starts_with(' ') || line.starts_with('\t') || py_strip(line).is_empty() {
            i += 1;
            continue;
        }
        break;
    }
    let rendered = render_map(mapping, "  ");
    if !rendered.is_empty() {
        out.push(rendered);
        return out.join("\n");
    }
    rendered
}

fn dict_contains_key(value: &Value, key: &str) -> bool {
    matches!(value, Value::Object(map) if map.contains_key(key))
}

fn dict_get<'a>(value: &'a Value, key: &str) -> Option<&'a Value> {
    match value {
        Value::Object(map) => map.get(key),
        _ => None,
    }
}

fn merge_user_value(user_val: &Value) -> String {
    let uv = py_strip(&value_str(user_val)).to_string();
    if let Some(caps) = clean_scalar_re().captures(&uv) {
        let clean_val = py_strip(caps.get(1).map_or("", |m| m.as_str())).to_string();
        if let Some(cmt) = caps.get(2) {
            return format!("{clean_val} {}", py_strip(cmt.as_str()));
        }
        return clean_val;
    }
    uv
}

fn clean_scalar_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| re(r"^([^#]+?)\s*(#.*)?$"))
}

/// Port of `merge_config` (`src/utils/assfixer.py:1206`).
pub fn merge_config(
    template_yaml: String,
    user_data: Value,
    key_types: Value,
) -> Result<String, String> {
    let lines = py_splitlines(&template_yaml);
    let n = lines.len();
    let mut out_lines: Vec<String> = Vec::new();
    let mut i = 0usize;
    while i < n {
        let line = lines[i];
        let stripped = py_strip(line);
        if stripped.is_empty() || stripped.starts_with('#') {
            out_lines.push(py_rstrip_line(line).to_string());
            i += 1;
            continue;
        }
        let Some((key, value)) = parse_key_value(line) else {
            out_lines.push(py_rstrip_line(line).to_string());
            i += 1;
            continue;
        };
        let ktype = match &key_types {
            Value::Object(_) => dict_get(&key_types, &key)
                .and_then(Value::as_str)
                .unwrap_or(TYPE_UNKNOWN)
                .to_string(),
            other => {
                return Err(format!(
                    "AttributeError: '{}' object has no attribute 'get'",
                    py_type_name(other)
                ));
            }
        };
        if !matches!(user_data, Value::Object(_)) {
            if matches!(user_data, Value::Array(_) | Value::String(_)) && false {
                return Err(format!(
                    "TypeError: argument of type '{}' is not iterable",
                    py_type_name(&user_data)
                ));
            }
            return Err(format!(
                "AttributeError: '{}' object has no attribute 'get'",
                py_type_name(&user_data)
            ));
        }
        let u_val = dict_get(&user_data, &key).cloned();
        let u_truthy = u_val.as_ref().is_some_and(py_truthy);
        if !u_truthy && (!dict_contains_key(&user_data, &key) || is_inline_empty_container(&value))
        {
            out_lines.push(py_rstrip_line(line).to_string());
            i += 1;
            while i < n && (lines[i].starts_with("  ") || py_strip(lines[i]).is_empty()) {
                out_lines.push(py_rstrip_line(lines[i]).to_string());
                i += 1;
            }
            continue;
        }
        if is_inline_empty_container(&value) && u_truthy {
            let mut skip_to = i + 1;
            while skip_to < n
                && (lines[skip_to].starts_with("  ") || py_strip(lines[skip_to]).is_empty())
            {
                skip_to += 1;
            }
            match u_val.as_ref() {
                Some(Value::Array(items)) => {
                    out_lines.push(format!("{key}:"));
                    out_lines.push(render_list(items, "  "));
                    while skip_to < n
                        && (lines[skip_to].starts_with("  ") || py_strip(lines[skip_to]).is_empty())
                    {
                        skip_to += 1;
                    }
                }
                Some(Value::Object(_)) => {
                    let mapping = u_val.clone().unwrap_or(Value::Null);
                    out_lines.push(format!("{key}:"));
                    out_lines.push(render_block_with_template_notes(
                        &lines, skip_to, n, &mapping,
                    ));
                    while skip_to < n
                        && (lines[skip_to].starts_with("  ") || py_strip(lines[skip_to]).is_empty())
                    {
                        skip_to += 1;
                    }
                }
                _ => {
                    out_lines.push(format!("{key}:"));
                }
            }
            i = skip_to;
            continue;
        }
        if !value.is_empty() && !value.starts_with('#') {
            let user_val = dict_get(&user_data, &key);
            if let Some(Value::String(s)) = user_val
                && !s.is_empty()
            {
                let uv = merge_user_value(&Value::String(s.clone()));
                out_lines.push(format!("{key}: {uv}"));
            } else {
                out_lines.push(format!("{key}: {value}"));
            }
            i += 1;
            continue;
        }
        out_lines.push(format!("{key}:"));
        i += 1;
        while i < n && lines[i].starts_with("  ") {
            i += 1;
        }
        let user_val = dict_get(&user_data, &key);
        if key == IDLE_STATUS_KEY
            && let Some(v) = user_val
            && matches!(v, Value::Object(map) if !map.is_empty())
        {
            out_lines.push(render_submap(v, "  "));
        } else if ktype == TYPE_LIST
            || (ktype == TYPE_UNKNOWN && matches!(user_val, Some(Value::Array(_))))
        {
            if let Some(Value::Array(items)) = user_val
                && !items.is_empty()
            {
                out_lines.push(render_list(items, "  "));
            }
        } else if let Some(v) = user_val
            && matches!(v, Value::Object(_))
            && py_truthy(v)
            && matches!(
                ktype.as_str(),
                TYPE_UNKNOWN | TYPE_SUBMAP | TYPE_MAP | TYPE_MAP_OF_LISTS
            )
        {
            out_lines.push(render_map(v, "  "));
        }
    }
    let mut seen_template_keys: HashSet<String> = HashSet::new();
    for line in &lines {
        if let Some((key, _)) = parse_key_value(line) {
            seen_template_keys.insert(key);
        }
    }
    for (pkey, pktype) in KNOWN_PLUGIN_KEYS {
        let pkey = *pkey;
        let present = match &user_data {
            Value::Object(map) => map.contains_key(pkey),
            Value::Array(items) => items.iter().any(|v| v.as_str() == Some(pkey)),
            Value::String(text) => text.contains(pkey),
            other => {
                return Err(format!(
                    "TypeError: argument of type '{}' is not iterable",
                    py_type_name(other)
                ));
            }
        };
        if present && !seen_template_keys.contains(pkey) {
            let Some(u_val) = dict_get(&user_data, pkey) else {
                continue;
            };
            if !py_truthy(u_val) {
                continue;
            }
            out_lines.push(String::new());
            out_lines.push(format!("{pkey}:"));
            if *pktype == TYPE_LIST || matches!(u_val, Value::Array(_)) {
                if let Value::Array(items) = u_val {
                    out_lines.push(render_list(items, "  "));
                }
            } else if *pktype == TYPE_MAP
                || *pktype == TYPE_MAP_OF_LISTS
                || matches!(u_val, Value::Object(_))
            {
                out_lines.push(render_map(u_val, "  "));
            }
        }
    }
    Ok(format!("{}\n", out_lines.join("\n")))
}
