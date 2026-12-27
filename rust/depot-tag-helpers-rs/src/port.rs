//! The Rust port of `src/utils/depot_tag_helpers.py`.
//!
//! Return `Err` where the source throws or raises: the caller gets an error there too.

#![forbid(unsafe_code)]

use regex::Regex;
use serde_json::Value;
use std::sync::OnceLock;

const LANG_TABLE: &[(&str, &str)] = &[
    ("arabic", "AR"),
    ("brazilian", "BR"),
    ("portuguese-brazil", "BR"),
    ("bulgarian", "BG"),
    ("czech", "CS"),
    ("danish", "DA"),
    ("dutch", "NL"),
    ("english", "EN"),
    ("finnish", "FI"),
    ("french", "FR"),
    ("german", "DE"),
    ("greek", "EL"),
    ("hungarian", "HU"),
    ("indonesian", "ID"),
    ("italian", "IT"),
    ("japanese", "JA"),
    ("koreana", "KO"),
    ("korean", "KO"),
    ("latam", "ES-419"),
    ("norwegian", "NO"),
    ("polish", "PL"),
    ("portuguese", "PT"),
    ("romanian", "RO"),
    ("russian", "RU"),
    ("schinese", "ZH-CN"),
    ("simplified chinese", "ZH-CN"),
    ("spanish", "ES"),
    ("swedish", "SV"),
    ("tchinese", "ZH-TW"),
    ("traditional chinese", "ZH-TW"),
    ("thai", "TH"),
    ("turkish", "TR"),
    ("ukrainian", "UK"),
    ("vietnamese", "VI"),
];

fn py_isspace(c: char) -> bool {
    c.is_whitespace() || ('\u{1c}'..='\u{1f}').contains(&c)
}

fn py_strip(text: &str) -> &str {
    text.trim_matches(py_isspace)
}

fn py_lower(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len());
    for (index, &c) in chars.iter().enumerate() {
        if c == '\u{03A3}'
            && let Some(&prev) = chars[..index]
                .iter()
                .rev()
                .find(|&&p| !is_case_ignorable(p))
            && is_cased(prev)
            && {
                let next = chars[index + 1..].iter().find(|&&n| !is_case_ignorable(n));
                !next.is_some_and(|&n| is_cased(n))
            }
        {
            out.push('\u{03C2}');
        } else {
            for lower in c.to_lowercase() {
                out.push(lower);
            }
        }
    }
    out
}

fn is_case_ignorable(c: char) -> bool {
    let cp = c as u32;
    matches!(
        cp,
        0x27 | 0x2E | 0x3A | 0xB7 | 0x387 | 0x55F | 0x5F4 | 0x2018
            ..=0x2019 | 0x2024 | 0x2027 | 0xFE13 | 0xFE52 | 0xFE55 | 0xFF07 | 0xFF0E | 0xFF1A
    ) || ('\u{0300}'..='\u{036F}').contains(&c)
        || ('\u{1AB0}'..='\u{1AFF}').contains(&c)
        || ('\u{1DC0}'..='\u{1DFF}').contains(&c)
        || ('\u{20D0}'..='\u{20FF}').contains(&c)
        || ('\u{FE00}'..='\u{FE0F}').contains(&c)
        || ('\u{FE20}'..='\u{FE2F}').contains(&c)
        || c == '\u{200D}'
}

fn is_cased(c: char) -> bool {
    c.is_uppercase()
        || c.is_lowercase()
        || matches!(
            c,
            '\u{00DF}'
                | '\u{1C5}'
                | '\u{1C8}'
                | '\u{1CB}'
                | '\u{1F2}'
                | '\u{1FBC}'
                | '\u{1FCC}'
                | '\u{1FFC}'
        )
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

fn titlecase_char(c: char) -> String {
    let cp = c as u32;
    let special = matches!(
        cp,
        0x00DF
            | 0x01C4..=0x01CC
            | 0x01F1..=0x01F3
            | 0x0587
            | 0x10D0..=0x10FA
            | 0x10FD..=0x10FF
            | 0x1F80..=0x1FAF
            | 0x1FB2..=0x1FB4
            | 0x1FB7
            | 0x1FBC
            | 0x1FC2..=0x1FC4
            | 0x1FC7
            | 0x1FCC
            | 0x1FF2..=0x1FF4
            | 0x1FF7
            | 0x1FFC
            | 0xFB00..=0xFB06
            | 0xFB13..=0xFB17
    );
    if special {
        let lower = py_lower(&c.to_string());
        let mut chars = lower.chars();
        let first = chars.next();
        match first {
            Some(f) => {
                let mut out = py_upper(&f.to_string());
                out.extend(chars);
                out
            }
            None => String::new(),
        }
    } else {
        py_upper(&c.to_string())
    }
}

fn py_capitalize(text: &str) -> String {
    let mut chars = text.chars();
    match chars.next() {
        Some(first) => {
            let mut out = titlecase_char(first);
            let rest: String = chars.collect();
            out.push_str(&py_lower(&rest));
            out
        }
        None => String::new(),
    }
}

fn lang_lookup(key: &str) -> Option<&'static str> {
    LANG_TABLE
        .iter()
        .find(|(name, _)| *name == key)
        .map(|(_, code)| *code)
}

fn lang_regexes() -> &'static [Regex; 3] {
    static RES: OnceLock<[Regex; 3]> = OnceLock::new();
    RES.get_or_init(|| {
        let codes = "ar|bg|cs|da|de|el|en|es|fi|fr|hu|id|it|ja|ko|nl|no|pl|pt|pt-br|br|ro|ru|sv|th|tr|uk|vi|zh|zh-cn|zh-tw";
        let names = "arabic|brazilian|czech|danish|dutch|english|finnish|french|german|greek|hungarian|indonesian|italian|japanese|korean|norwegian|polish|portuguese|romanian|russian|spanish|swedish|thai|turkish|ukrainian|vietnamese";
        let p1 = format!(r"(?i)\[({codes})\]");
        let p2 = format!(r"(?i)\b({names})\s+(?:voice|audio|language|subs|subtitles)\b");
        let p3 = format!(r"(?i)(?:voice|audio|language)\s+pack\s*[-–:]\s*({names})");
        [
            // INFALLIBLE: fixed regex fragments with no user input.
            Regex::new(&p1).expect("lang regex 1"),
            // INFALLIBLE: fixed regex fragments with no user input.
            Regex::new(&p2).expect("lang regex 2"),
            // INFALLIBLE: fixed regex fragments with no user input.
            Regex::new(&p3).expect("lang regex 3"),
        ]
    })
}

fn dict_get<'a>(value: &'a Value, key: &str) -> Option<&'a Value> {
    match value {
        Value::Object(map) => {
            if map.len() == 1
                && let Some(inner) = map.get("$object").and_then(Value::as_object)
            {
                return inner.get(key);
            }
            if map.len() == 1
                && let Some(pairs) = map.get("$dict").and_then(Value::as_array)
            {
                for pair in pairs {
                    if let Some(Value::Array(kv)) = Some(pair)
                        && kv.len() >= 2
                        && kv[0].as_str() == Some(key)
                    {
                        return kv.get(1);
                    }
                }
                return None;
            }
            map.get(key)
        }
        _ => None,
    }
}

fn py_truthy(value: &Value) -> bool {
    match value {
        Value::Null => false,
        Value::Bool(flag) => *flag,
        Value::Number(number) => {
            if number.is_f64() {
                number.as_f64().is_some_and(|f| f != 0.0)
            } else {
                number
                    .as_i64()
                    .map_or_else(|| number.as_u64().is_some_and(|u| u != 0), |i| i != 0)
            }
        }
        Value::String(text) => !text.is_empty(),
        Value::Array(items) => !items.is_empty(),
        Value::Object(map) => {
            if map.len() == 1
                && let Some(inner) = map.get("$object").and_then(Value::as_object)
            {
                return !inner.is_empty();
            }
            if map.len() == 1
                && let Some(pairs) = map.get("$dict").and_then(Value::as_array)
            {
                return !pairs.is_empty();
            }
            !map.is_empty()
        }
    }
}

fn py_str(value: &Value) -> String {
    match value {
        Value::Null => "None".to_string(),
        Value::Bool(true) => "True".to_string(),
        Value::Bool(false) => "False".to_string(),
        Value::String(text) => text.clone(),
        Value::Number(number) => {
            if let Some(i) = number.as_i64() {
                i.to_string()
            } else if let Some(u) = number.as_u64() {
                u.to_string()
            } else {
                number.to_string()
            }
        }
        Value::Array(items) => {
            let parts: Vec<String> = items.iter().map(py_repr).collect();
            format!("[{}]", parts.join(", "))
        }
        Value::Object(map) => {
            if map.len() == 1
                && let Some(inner) = map.get("$num").and_then(Value::as_str)
            {
                return inner.to_string();
            }
            if map.len() == 1
                && let Some(inner) = map.get("$int").and_then(Value::as_str)
            {
                return inner.to_string();
            }
            let parts: Vec<String> = map
                .iter()
                .map(|(k, v)| format!("{}: {}", py_repr_str(k), py_repr(v)))
                .collect();
            format!("{{{}}}", parts.join(", "))
        }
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
            c if (c as u32) < 0x20 || (0x7f..=0x9f).contains(&(c as u32)) => {
                out.push_str(&format!("\\x{:02x}", c as u32));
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

fn field_text(value: &Value, key: &str) -> String {
    match dict_get(value, key) {
        Some(item) => py_str(item),
        None => String::new(),
    }
}

/// Port of `extract_language_code` (`src/utils/depot_tag_helpers.py:66`).
///
/// `desc` defaults to `""` in the source.
pub fn extract_language_code(
    depot_data: serde_json::Value,
    desc: String,
) -> Result<Option<String>, String> {
    let data = if !depot_data.is_object() {
        Value::Object(Default::default())
    } else {
        depot_data
    };
    if !matches!(data, Value::Object(_)) {
        return Ok(None);
    }
    let lang_raw = dict_get(&data, "language").cloned().unwrap_or(Value::Null);
    let lang_text = if py_truthy(&lang_raw) {
        py_str(&lang_raw)
    } else {
        String::new()
    };
    let lang_field = py_lower(py_strip(&lang_text));
    if !lang_field.is_empty() && !matches!(lang_field.as_str(), "all" | "none" | "shared") {
        if let Some(code) = lang_lookup(&lang_field) {
            return Ok(Some(code.to_string()));
        }
        let len = lang_field.chars().count();
        if len == 2 || len == 5 {
            return Ok(Some(py_upper(&lang_field)));
        }
    }
    let text_to_check = format!(
        "{} {} {}",
        desc,
        field_text(&data, "desc"),
        field_text(&data, "name")
    );
    for pat in lang_regexes().iter() {
        if let Some(m) = pat.captures(&text_to_check) {
            let Some(group) = m.get(1) else { continue };
            let val = py_lower(group.as_str());
            if let Some(code) = lang_lookup(&val) {
                return Ok(Some(code.to_string()));
            }
            return Ok(Some(py_upper(&val)));
        }
    }
    Ok(None)
}

/// Port of `extract_arch_code` (`src/utils/depot_tag_helpers.py:196`).
///
/// `desc` defaults to `""` in the source.
pub fn extract_arch_code(
    depot_data: serde_json::Value,
    desc: String,
) -> Result<Option<String>, String> {
    let data = if depot_data.is_object() {
        depot_data
    } else {
        Value::Object(Default::default())
    };
    let direct = dict_get(&data, "osarch").cloned().unwrap_or(Value::Null);
    let config = dict_get(&data, "config").cloned().unwrap_or(Value::Null);
    let from_config = if config.is_object() {
        dict_get(&config, "osarch").cloned().unwrap_or(Value::Null)
    } else {
        Value::Null
    };
    let chosen = if py_truthy(&direct) {
        direct
    } else if py_truthy(&from_config) {
        from_config
    } else {
        Value::String(String::new())
    };
    let arch = py_lower(py_strip(&py_str(&chosen)));
    if matches!(
        arch.as_str(),
        "64" | "x64" | "amd64" | "x86_64" | "win64" | "linux64"
    ) {
        return Ok(Some("x64".to_string()));
    }
    if matches!(
        arch.as_str(),
        "32" | "86" | "x86" | "win32" | "i386" | "i686"
    ) {
        return Ok(Some("x86".to_string()));
    }
    let text = py_lower(&format!(
        "{} {} {}",
        desc,
        field_text(&data, "desc"),
        field_text(&data, "name")
    ));
    if ["64-bit", "64 bit", "x64", "win64", "[64]", "[x64]"]
        .iter()
        .any(|k| text.contains(k))
    {
        return Ok(Some("x64".to_string()));
    }
    if ["32-bit", "32 bit", "x86", "win32", "[32]", "[x86]"]
        .iter()
        .any(|k| text.contains(k))
    {
        return Ok(Some("x86".to_string()));
    }
    Ok(None)
}

/// Port of `get_os_tag` (`src/utils/depot_tag_helpers.py:223`).
pub fn get_os_tag(oslist: Option<String>) -> Result<String, String> {
    let Some(oslist) = oslist.filter(|s| !s.is_empty()) else {
        return Ok(String::new());
    };
    let os_str = py_lower(py_strip(&oslist));
    let mut platforms = Vec::new();
    if os_str.contains("windows") || os_str.contains("win") {
        platforms.push("WINDOWS");
    }
    if os_str.contains("linux") {
        platforms.push("LINUX");
    }
    if os_str.contains("macos") || os_str.contains("macosx") || os_str.contains("apple") {
        platforms.push("MACOS");
    }
    if os_str.contains("android") {
        platforms.push("ANDROID");
    }
    if platforms.len() > 1 || os_str.contains("all") || os_str.contains("shared") {
        return Ok(String::new());
    }
    if platforms.len() == 1 {
        return Ok(format!("[{}]", platforms[0]));
    }
    Ok(format!("[{}]", py_upper(&oslist)))
}

/// Port of `get_os_display_name` (`src/utils/depot_tag_helpers.py:245`).
pub fn get_os_display_name(oslist: Option<String>) -> Result<String, String> {
    let Some(oslist) = oslist.filter(|s| !s.is_empty()) else {
        return Ok(String::new());
    };
    let os_str = py_lower(py_strip(&oslist));
    if [
        "windows", "win", "linux", "macos", "macosx", "apple", "android", "all",
    ]
    .iter()
    .any(|k| os_str.contains(k))
    {
        return Ok(String::new());
    }
    Ok(format!("[{}]", py_capitalize(&oslist)))
}
