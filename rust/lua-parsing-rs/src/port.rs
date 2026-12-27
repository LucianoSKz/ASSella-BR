//! The Rust port of `src/utils/lua_parsing.py`.
//!
//! Replace each `unimplemented!` with the port of the source function. Return `Err` where
//! the source throws or raises: the caller gets an error there too. After changing a
//! signature, run `rust-anything refresh` to regenerate the bindings. `rust-anything diff` checks
//! behavior against what the source recorded.

#![forbid(unsafe_code)]

use regex::Regex;
use serde_json::{Map, Value, json};
use std::collections::{HashMap, HashSet};
use std::sync::OnceLock;

const WS: &str = r"[\s\x{1c}-\x{1f}]";
const NON_TOKEN_CLASS: &str = r#"[^"'\s\x{1c}-\x{1f},)]"#;

fn compile_static(pattern: &str) -> Regex {
    // INFALLIBLE: fixed literal pattern, compiles for any input.
    Regex::new(pattern).expect("static lua regex compiles")
}

fn cached_addappid_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        compile_static(&format!(
            r#"(?i)addappid\({WS}*(\d+){WS}*(?:,{WS}*(\d+))?(?:,{WS}*["']([^"']+)["'])?"#,
            WS = WS
        ))
    })
}

fn cached_setmanifest_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        compile_static(&format!(
            r#"(?i)setManifestid\({WS}*(\d+){WS}*,{WS}*["']([^"']+)["']"#,
            WS = WS
        ))
    })
}

fn cached_addtoken_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        compile_static(&format!(
            r#"(?i)addtoken\({WS}*(\d+){WS}*,{WS}*["']([^"']+)["']"#,
            WS = WS
        ))
    })
}

fn line_addappid_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        compile_static(&format!(
            r#"(?i)(--{WS}*)?addappid\({WS}*(\d+){WS}*(?:,{WS}*(\d+))?(?:,{WS}*["']([^"']*)["'])?{WS}*\)(.*)"#,
            WS = WS
        ))
    })
}

fn line_setmanifest_re() -> &'static Regex {
    cached_setmanifest_re()
}

fn extract_token_any_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        compile_static(&format!(
            r#"(?i)addtoken{WS}*\({WS}*[0-9]+{WS}*,{WS}*["']?({NON_TOKEN_CLASS}+)["']?{WS}*\)"#,
            WS = WS,
            NON_TOKEN_CLASS = NON_TOKEN_CLASS
        ))
    })
}

fn extract_all_tokens_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        compile_static(&format!(
            r#"(?i)addtoken{WS}*\({WS}*(\d+){WS}*,{WS}*["']?({NON_TOKEN_CLASS}+)["']?{WS}*\)"#,
            WS = WS,
            NON_TOKEN_CLASS = NON_TOKEN_CLASS
        ))
    })
}

fn has_token_any_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| compile_static(&format!(r#"(?i)addtoken{WS}*\({WS}*[0-9]+"#, WS = WS)))
}

fn py_isspace(c: char) -> bool {
    c.is_whitespace() || ('\u{1c}'..='\u{1f}').contains(&c)
}

fn py_strip(text: &str) -> &str {
    text.trim_matches(py_isspace)
}

fn strip_quotes(text: &str) -> &str {
    text.trim_matches(|c| c == '"' || c == '\'')
}

fn py_upper(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        for upper in c.to_uppercase() {
            out.push(upper);
        }
    }
    out
}

fn py_truthy(value: &Value) -> bool {
    match value {
        Value::Null => false,
        Value::Bool(flag) => *flag,
        Value::Number(number) => {
            if let Some(i) = number.as_i64() {
                i != 0
            } else if let Some(u) = number.as_u64() {
                u != 0
            } else if let Some(f) = number.as_f64() {
                f != 0.0
            } else {
                true
            }
        }
        Value::String(text) => !text.is_empty(),
        Value::Array(items) => !items.is_empty(),
        Value::Object(map) => !map.is_empty(),
    }
}

fn py_float_repr(value: f64) -> String {
    if value.is_nan() {
        return "nan".to_string();
    }
    if value.is_infinite() {
        return if value > 0.0 { "inf" } else { "-inf" }.to_string();
    }
    if value == 0.0 {
        return if value.is_sign_negative() {
            "-0.0"
        } else {
            "0.0"
        }
        .to_string();
    }
    let sign = if value < 0.0 { "-" } else { "" };
    let magnitude = value.abs();
    let sci = format!("{:e}", magnitude);
    let Some((mantissa, exponent)) = sci.split_once('e') else {
        return format!("{value:?}");
    };
    let exponent: i32 = exponent.parse().unwrap_or(0);
    let digits: String = mantissa.chars().filter(|c| *c != '.').collect();
    let digits = digits.trim_end_matches('0');
    let digits = if digits.is_empty() { "0" } else { digits };
    let len = digits.len() as i32;
    if (-4..16).contains(&exponent) {
        if exponent >= 0 {
            let int_len = exponent + 1;
            if len <= int_len {
                let mut out = digits.to_string();
                out.push_str(&"0".repeat((int_len - len) as usize));
                out.push_str(".0");
                return format!("{sign}{out}");
            }
            let (whole, frac) = digits.split_at(int_len as usize);
            return format!("{sign}{whole}.{frac}");
        }
        let zeros = (-exponent - 1) as usize;
        return format!("{sign}0.{}{digits}", "0".repeat(zeros));
    }
    let head = &digits[..1];
    let tail = &digits[1..];
    let exp_sign = if exponent >= 0 { '+' } else { '-' };
    let exp_abs = exponent.abs();
    if tail.is_empty() {
        format!("{sign}{head}e{exp_sign}{exp_abs:02}")
    } else {
        format!("{sign}{head}.{tail}e{exp_sign}{exp_abs:02}")
    }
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
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if c == quote => {
                out.push('\\');
                out.push(c);
            }
            c if (c as u32) < 0x20 || c as u32 == 0x7f => {
                out.push_str(&format!("\\x{:02x}", c as u32));
            }
            c => out.push(c),
        }
    }
    out.push(quote);
    out
}

fn py_str(value: &Value) -> String {
    match value {
        Value::Null => "None".to_string(),
        Value::Bool(true) => "True".to_string(),
        Value::Bool(false) => "False".to_string(),
        Value::Number(number) => {
            if let Some(i) = number.as_i64() {
                i.to_string()
            } else if let Some(u) = number.as_u64() {
                u.to_string()
            } else if let Some(f) = number.as_f64() {
                py_float_repr(f)
            } else {
                number.to_string()
            }
        }
        Value::String(text) => text.clone(),
        Value::Array(items) => {
            let parts: Vec<String> = items.iter().map(py_repr).collect();
            format!("[{}]", parts.join(", "))
        }
        Value::Object(map) => {
            if map.len() == 1 {
                if let Some(Value::String(text)) = map.get("$int") {
                    return text.clone();
                }
                if let Some(Value::String(text)) = map.get("$num") {
                    return match text.as_str() {
                        "NaN" => "nan".to_string(),
                        "Infinity" => "inf".to_string(),
                        "-Infinity" => "-inf".to_string(),
                        other => other.to_string(),
                    };
                }
                if let Some(Value::Array(items)) = map.get("$tuple") {
                    let parts: Vec<String> = items.iter().map(py_repr).collect();
                    if parts.len() == 1 {
                        return format!("({},)", parts[0]);
                    }
                    return format!("({})", parts.join(", "));
                }
                if let Some(Value::Array(items)) = map.get("$set") {
                    let parts: Vec<String> = items.iter().map(py_repr).collect();
                    if parts.is_empty() {
                        return "set()".to_string();
                    }
                    return format!("{{{}}}", parts.join(", "));
                }
            }
            let parts: Vec<String> = map
                .iter()
                .map(|(key, item)| format!("{}: {}", py_repr_str(key), py_repr(item)))
                .collect();
            format!("{{{}}}", parts.join(", "))
        }
    }
}

fn py_repr(value: &Value) -> String {
    match value {
        Value::String(text) => py_repr_str(text),
        other => py_str(other),
    }
}

fn comment_spans_chars(chars: &[char]) -> Vec<(usize, usize)> {
    let mut spans: Vec<(usize, usize)> = Vec::new();
    let length = chars.len();
    let mut index = 0usize;
    let mut quote: Option<char> = None;
    while index < length {
        let ch = chars[index];
        if let Some(active) = quote {
            if ch == '\\' && active == '"' {
                index += 2;
                continue;
            }
            if ch == active {
                quote = None;
            }
        } else if ch == '\'' || ch == '"' {
            quote = Some(ch);
        } else if ch == '-' && index + 1 < length && chars[index + 1] == '-' {
            let end = chars[index..]
                .iter()
                .position(|&c| c == '\n')
                .map(|offset| index + offset)
                .unwrap_or(length);
            spans.push((index, end));
            index = end;
            continue;
        }
        index += 1;
    }
    spans
}

fn comment_spans_bytes(content: &str) -> Vec<(usize, usize)> {
    let chars: Vec<char> = content.chars().collect();
    let spans = comment_spans_chars(&chars);
    if spans.is_empty() {
        return spans;
    }
    let mut offsets: Vec<usize> = content.char_indices().map(|(index, _)| index).collect();
    offsets.push(content.len());
    spans
        .into_iter()
        .map(|(start, end)| (offsets[start], offsets[end]))
        .collect()
}

fn capture_groups(caps: &regex::Captures<'_>) -> Vec<Option<String>> {
    caps.iter()
        .skip(1)
        .map(|group| group.map(|m| m.as_str().to_string()))
        .collect()
}

fn is_live_position(position: usize, spans: &[(usize, usize)], starts: &[usize]) -> bool {
    let count = starts.partition_point(|&start| start <= position);
    !(count > 0 && position < spans[count - 1].1)
}

fn live_capture_groups(content: &str, re: &Regex) -> Vec<Vec<Option<String>>> {
    let spans = comment_spans_bytes(content);
    if spans.is_empty() {
        return re
            .captures_iter(content)
            .map(|c| capture_groups(&c))
            .collect();
    }
    let starts: Vec<usize> = spans.iter().map(|span| span.0).collect();
    let mut out: Vec<Vec<Option<String>>> = Vec::new();
    for caps in re.captures_iter(content) {
        let Some(full) = caps.get(0) else {
            continue;
        };
        if !is_live_position(full.start(), &spans, &starts) {
            continue;
        }
        out.push(capture_groups(&caps));
    }
    out
}

fn find_live_groups(content: &str, re: &Regex) -> Option<Vec<Option<String>>> {
    let spans = comment_spans_bytes(content);
    if spans.is_empty() {
        return re.captures(content).map(|c| capture_groups(&c));
    }
    let starts: Vec<usize> = spans.iter().map(|span| span.0).collect();
    for caps in re.captures_iter(content) {
        let Some(full) = caps.get(0) else {
            continue;
        };
        if is_live_position(full.start(), &spans, &starts) {
            return Some(capture_groups(&caps));
        }
    }
    None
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

/// Port of `comment_spans` (`src/utils/lua_parsing.py:50`).
pub fn comment_spans(content: String) -> Result<Vec<Value>, String> {
    let chars: Vec<char> = content.chars().collect();
    let spans = comment_spans_chars(&chars);
    Ok(spans
        .into_iter()
        .map(|(start, end)| json!({"$tuple": [start, end]}))
        .collect())
}

/// Port of `is_placeholder_key` (`src/utils/lua_parsing.py:136`).
pub fn is_placeholder_key(value: String) -> Result<bool, String> {
    let stripped = strip_quotes(py_strip(&value));
    if stripped.is_empty() {
        return Ok(true);
    }
    let upper = py_upper(stripped);
    Ok(matches!(
        upper.as_str(),
        "MISSING_KEY" | "" | "0" | "NULL" | "NONE" | "UNKNOWN"
    ))
}

/// Port of `is_real_key` (`src/utils/lua_parsing.py:144`).
pub fn is_real_key(value: String) -> Result<bool, String> {
    let text = py_strip(&value);
    Ok(text.len() == 64 && text.bytes().all(|b| b.is_ascii_hexdigit()))
}

/// Port of `smart_merge_lua` (`src/utils/lua_parsing.py:149`).
///
/// `extra_depot_keys` defaults to `None` in the source.
pub fn smart_merge_lua(
    new_lua: String,
    cached_lua: String,
    extra_depot_keys: Option<Value>,
) -> Result<String, String> {
    let mut cached_keys: HashMap<String, String> = HashMap::new();
    let mut cached_manifests: HashMap<String, String> = HashMap::new();
    let mut cached_token: Option<(String, String)> = None;
    let mut cached_appids_order: Vec<String> = Vec::new();
    let mut cached_appids: HashSet<String> = HashSet::new();

    if let Some(value) = &extra_depot_keys
        && py_truthy(value)
    {
        let entries = match value {
            Value::Object(map) => {
                if map.len() == 1 {
                    if let Some(Value::Object(inner)) = map.get("$object") {
                        inner
                            .iter()
                            .map(|(key, item)| (key.clone(), item.clone()))
                            .collect()
                    } else if let Some(Value::Array(pairs)) = map.get("$dict") {
                        let mut out: Vec<(String, Value)> = Vec::new();
                        for pair in pairs {
                            if let Value::Array(kv) = pair
                                && kv.len() == 2
                            {
                                out.push((py_str(&kv[0]), kv[1].clone()));
                            }
                        }
                        out
                    } else {
                        map.iter()
                            .map(|(key, item)| (key.clone(), item.clone()))
                            .collect()
                    }
                } else {
                    map.iter()
                        .map(|(key, item)| (key.clone(), item.clone()))
                        .collect()
                }
            }
            Value::Array(_) => {
                return Err("AttributeError: 'list' object has no attribute 'items'".to_string());
            }
            Value::String(_) => {
                return Err("AttributeError: 'str' object has no attribute 'items'".to_string());
            }
            Value::Number(_) => {
                return Err("AttributeError: 'int' object has no attribute 'items'".to_string());
            }
            Value::Bool(_) => {
                return Err("AttributeError: 'bool' object has no attribute 'items'".to_string());
            }
            Value::Null => Vec::new(),
        };
        for (did, key_value) in entries {
            if py_truthy(&key_value) {
                let text = py_str(&key_value);
                if !is_placeholder_key(text.clone())? {
                    cached_keys.insert(did, strip_quotes(&text).to_string());
                }
            }
        }
    }

    if !cached_lua.is_empty() {
        for groups in live_capture_groups(&cached_lua, cached_addappid_re()) {
            let did = groups.first().and_then(|g| g.clone()).unwrap_or_default();
            if cached_appids.insert(did.clone()) {
                cached_appids_order.push(did.clone());
            }
            if let Some(Some(raw_key)) = groups.get(2)
                && !raw_key.is_empty()
                && !is_placeholder_key(raw_key.clone())?
            {
                cached_keys.insert(did, raw_key.clone());
            }
        }

        for groups in live_capture_groups(&cached_lua, cached_setmanifest_re()) {
            let did = groups.first().and_then(|g| g.clone()).unwrap_or_default();
            let gid = groups.get(1).and_then(|g| g.clone()).unwrap_or_default();
            cached_manifests.insert(did, gid);
        }

        if let Some(groups) = find_live_groups(&cached_lua, cached_addtoken_re()) {
            let aid = groups.first().and_then(|g| g.clone()).unwrap_or_default();
            let token = groups.get(1).and_then(|g| g.clone()).unwrap_or_default();
            cached_token = Some((aid, token));
        }
    }

    let mut new_appids: HashSet<String> = HashSet::new();
    let mut new_manifest_dids: HashSet<String> = HashSet::new();
    let mut merged_lines: Vec<String> = Vec::new();

    for line in py_splitlines(&new_lua) {
        if let Some(caps) = line_addappid_re().captures(line) {
            let mut is_comm = caps.get(1).is_some();
            let did = caps
                .get(2)
                .map(|m| m.as_str().to_string())
                .unwrap_or_default();
            let flag = caps
                .get(3)
                .map(|m| m.as_str().to_string())
                .filter(|s| !s.is_empty())
                .unwrap_or_else(|| "1".to_string());
            let mut key = caps
                .get(4)
                .map(|m| m.as_str().to_string())
                .unwrap_or_default();
            let mut tail = caps
                .get(5)
                .map(|m| m.as_str().to_string())
                .unwrap_or_default();
            new_appids.insert(did.clone());

            if (is_placeholder_key(key.clone())? || key.is_empty())
                && let Some(cached) = cached_keys.get(&did)
            {
                key = cached.clone();
                is_comm = false;
                if tail.contains("(no key available)") {
                    tail = tail.replace("(no key available)", "(restored from cache)");
                }
            }

            let prefix = if is_comm { "-- " } else { "" };
            let key_part = if key.is_empty() {
                String::new()
            } else {
                format!(", \"{key}\"")
            };
            merged_lines.push(format!("{prefix}addappid({did}, {flag}{key_part}){tail}"));
            continue;
        }

        if let Some(caps) = line_setmanifest_re().captures(line) {
            let did = caps
                .get(1)
                .map(|m| m.as_str().to_string())
                .unwrap_or_default();
            new_manifest_dids.insert(did);
        }

        merged_lines.push(line.to_string());
    }

    let has_token = if new_lua.is_empty() {
        false
    } else {
        find_live_groups(&new_lua, has_token_any_re()).is_some()
    };
    if !has_token && let Some((aid, token)) = &cached_token {
        merged_lines.push(format!("addtoken({aid}, \"{token}\")"));
    }

    let missing_depots: Vec<String> = cached_appids_order
        .iter()
        .filter(|did| !new_appids.contains(*did))
        .cloned()
        .collect();
    if !missing_depots.is_empty() {
        merged_lines.push(String::new());
        merged_lines.push("-- Depots preserved from previous cache".to_string());
        for did in &missing_depots {
            match cached_keys.get(did) {
                Some(key) if !key.is_empty() => {
                    merged_lines.push(format!("addappid({did}, 1, \"{key}\")"));
                }
                _ => {
                    merged_lines.push(format!("addappid({did})"));
                }
            }
            if let Some(gid) = cached_manifests.get(did)
                && !new_manifest_dids.contains(did)
            {
                merged_lines.push(format!("setManifestid({did}, \"{gid}\")"));
            }
        }
    }

    Ok(merged_lines.join("\n"))
}

fn int_marker_text(value: &Value) -> Option<String> {
    match value {
        Value::Object(map) if map.len() == 1 => {
            if let Some(Value::String(text)) = map.get("$int") {
                Some(text.clone())
            } else {
                None
            }
        }
        _ => None,
    }
}

/// Port of `coerce_depot_id` (`src/utils/lua_parsing.py:287`).
pub fn coerce_depot_id(value: Value) -> Result<Option<String>, String> {
    let text = match &value {
        Value::Null | Value::Bool(_) => return Ok(None),
        Value::Number(number) => {
            if let Some(i) = number.as_i64() {
                Some(i.to_string())
            } else if let Some(u) = number.as_u64() {
                Some(u.to_string())
            } else {
                return Ok(None);
            }
        }
        Value::String(text) => Some(py_strip(text).to_string()),
        other => match int_marker_text(other) {
            Some(text) => Some(text),
            None => return Ok(None),
        },
    };
    let Some(text) = text else {
        return Ok(None);
    };
    let valid = !text.is_empty() && text.len() <= 12 && text.bytes().all(|b| b.is_ascii_digit());
    Ok(if valid { Some(text) } else { None })
}

/// Port of `coerce_manifest_gid` (`src/utils/lua_parsing.py:306`).
pub fn coerce_manifest_gid(value: Value) -> Result<Option<String>, String> {
    let text = match &value {
        Value::Null | Value::Bool(_) => return Ok(None),
        Value::Number(number) => {
            if let Some(i) = number.as_i64() {
                Some(py_strip(&i.to_string()).to_string())
            } else if let Some(u) = number.as_u64() {
                Some(u.to_string())
            } else {
                return Ok(None);
            }
        }
        Value::String(text) => Some(py_strip(text).to_string()),
        other => match int_marker_text(other) {
            Some(text) => Some(py_strip(&text).to_string()),
            None => return Ok(None),
        },
    };
    let Some(text) = text else {
        return Ok(None);
    };
    let valid = !text.is_empty() && text.len() <= 24 && text.bytes().all(|b| b.is_ascii_digit());
    Ok(if valid { Some(text) } else { None })
}

fn find_live_token_for_aid(content: &str, aid: &str) -> Option<String> {
    let pattern = format!(
        r#"(?i)addtoken{WS}*\({WS}*{aid}{WS}*,{WS}*["']?({NON_TOKEN_CLASS}+)["']?{WS}*\)"#,
        WS = WS,
        NON_TOKEN_CLASS = NON_TOKEN_CLASS
    );
    let re = Regex::new(&pattern).ok()?;
    let groups = find_live_groups(content, &re)?;
    groups
        .first()
        .and_then(|g| g.clone())
        .map(|s| py_strip(&s).to_string())
}

fn content_has_live_token_for_aid(content: &str, aid: &str) -> bool {
    let pattern = format!(r#"(?i)addtoken{WS}*\({WS}*{aid}{WS}*,{WS}*"#, WS = WS);
    match Regex::new(&pattern) {
        Ok(re) => find_live_groups(content, &re).is_some(),
        Err(_) => false,
    }
}

/// Port of `extract_token` (`src/utils/lua_parsing.py:316`).
///
/// `appid` defaults to `None` in the source.
pub fn extract_token(content: String, appid: Option<Value>) -> Result<Option<String>, String> {
    if content.is_empty() {
        return Ok(None);
    }
    if let Some(appid_value) = &appid
        && !appid_value.is_null()
        && let Some(aid) = coerce_depot_id(appid_value.clone())?
    {
        return Ok(find_live_token_for_aid(&content, &aid));
    }
    let groups = find_live_groups(&content, extract_token_any_re());
    Ok(groups
        .and_then(|g| g.first().and_then(|x| x.clone()))
        .map(|s| py_strip(&s).to_string()))
}

/// Port of `extract_all_tokens` (`src/utils/lua_parsing.py:341`).
pub fn extract_all_tokens(content: String) -> Result<Value, String> {
    let mut tokens: Map<String, Value> = Map::new();
    if content.is_empty() {
        return Ok(Value::Object(tokens));
    }
    for groups in live_capture_groups(&content, extract_all_tokens_re()) {
        let aid = groups.first().and_then(|g| g.clone()).unwrap_or_default();
        let token = groups
            .get(1)
            .and_then(|g| g.clone())
            .map(|s| py_strip(&s).to_string())
            .unwrap_or_default();
        if !aid.is_empty() && !token.is_empty() {
            tokens.insert(aid, Value::String(token));
        }
    }
    Ok(Value::Object(tokens))
}

// Keep has_live_token semantics available for internal reuse parity with the source.
#[allow(dead_code)]
fn has_live_token(content: &str, appid: Option<Value>) -> Result<bool, String> {
    Ok(if content.is_empty() {
        false
    } else if let Some(appid_value) = &appid
        && !appid_value.is_null()
        && let Some(aid) = coerce_depot_id(appid_value.clone())?
    {
        content_has_live_token_for_aid(content, &aid)
    } else {
        find_live_groups(content, has_token_any_re()).is_some()
    })
}
