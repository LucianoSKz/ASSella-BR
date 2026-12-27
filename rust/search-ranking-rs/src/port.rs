//! The Rust port of `src/utils/search_ranking.py`.
//!
//! Replace each `unimplemented!` with the port of the source function. Return `Err` where
//! the source throws or raises: the caller gets an error there too. After changing a
//! signature, run `rust-anything refresh` to regenerate the bindings. `rust-anything diff` checks
//! behavior against what the source recorded.

#![forbid(unsafe_code)]

use serde_json::Value;

const BLACKLIST_PATTERNS: &[&str] = &[
    "soundtracks?",
    "sound tracks?",
    "ost",
    "original soundtrack",
    "piano collections?",
    "orchestras?",
    "orchestral",
    "world tour",
    "concerts?",
    "videos?",
    "artbooks?",
    "graphic novels?",
    "dlcs?",
    "demos?",
    "dedicated server",
    "servers?",
    "tools?",
    "sdks?",
    "3d print model",
    "wallpapers?",
    "digital contents?",
    "mod organizer",
    "ultimate collections?",
    "seekers edition",
    "trailers?",
    "shorts?",
    "teasers?",
    "the final hours",
    "season pass(?:es)?",
    "content packs?",
    "free editions?",
    "upgrades?",
    "mini soundtrack",
    "extra tracks?",
    "trial versions?",
    "beta(?:\\s+test)?",
    "benchmarks?",
];

const BLACKLIST_META_TOKENS: &[&str] = &[
    "dlc",
    "demo",
    "soundtrack",
    "music",
    "video",
    "ost",
    "piano",
    "orchestra",
    "tool",
    "server",
    "sdk",
    "artbook",
    "graphic novel",
    "trailer",
    "short",
    "teaser",
    "season pass",
    "content pack",
    "free edition",
    "upgrade",
    "trial",
    "beta",
    "benchmark",
    "extra tracks",
];

const RESULT_NAME_KEYS: &[&str] = &["game_name", "name", "title"];
const RESULT_ID_KEYS: &[&str] = &["game_id", "appid", "app_id", "id"];
const RESULT_FLAG_KEYS: &[&str] = &["is_dlc", "is_demo", "is_tool", "is_server", "is_soundtrack"];
const RESULT_META_KEYS: &[&str] = &["type", "app_type", "content_type", "category", "kind"];
const RESULT_META_LIST_KEYS: &[&str] = &["tags", "genres", "categories", "types"];

fn blacklist_name_re() -> &'static regex::Regex {
    static RE: std::sync::OnceLock<regex::Regex> = std::sync::OnceLock::new();
    RE.get_or_init(|| {
        let alternation = BLACKLIST_PATTERNS.join("|");
        // INFALLIBLE: alternation of fixed literal patterns, compiles for any input.
        regex::Regex::new(&format!(r"(?i)\b(?:{alternation})\b"))
            .expect("blacklist name regex compiles")
    })
}

fn language_variant_re() -> &'static regex::Regex {
    static RE: std::sync::OnceLock<regex::Regex> = std::sync::OnceLock::new();
    RE.get_or_init(|| {
        regex::Regex::new(
            r"(?i)\((?:english|french|german|russian|spanish|italian|japanese|korean|portuguese|polish|turkish|chinese)\)(?:\n)?\z",
        )
        // INFALLIBLE: fixed literal regex, compiles for any input.
        .expect("language variant regex compiles")
    })
}

fn non_alnum_re() -> &'static regex::Regex {
    static RE: std::sync::OnceLock<regex::Regex> = std::sync::OnceLock::new();
    RE.get_or_init(|| {
        // INFALLIBLE: fixed literal regex, compiles for any input.
        regex::Regex::new(r"[^a-z0-9]+").expect("normalize regex compiles")
    })
}

fn py_isspace(c: char) -> bool {
    c.is_whitespace() || ('\u{1c}'..='\u{1f}').contains(&c)
}

fn py_strip(text: &str) -> &str {
    text.trim_matches(py_isspace)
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
    let (mantissa, exponent) = match sci.split_once('e') {
        Some(parts) => parts,
        None => return format!("{value:?}"),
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

fn py_int_string(text: &str) -> Option<i128> {
    let trimmed = py_strip(text);
    if trimmed.is_empty() {
        return None;
    }
    let mut chars = trimmed.chars().peekable();
    let negative = match chars.peek() {
        Some('-') => {
            chars.next();
            true
        }
        Some('+') => {
            chars.next();
            false
        }
        _ => false,
    };
    let mut digits = String::new();
    let mut last_was_digit = false;
    for c in chars {
        if let Some(digit) = py_digit(c) {
            digits.push(char::from(b'0' + digit));
            last_was_digit = true;
        } else if c == '_' && last_was_digit {
            last_was_digit = false;
        } else {
            return None;
        }
    }
    if digits.is_empty() || !last_was_digit {
        return None;
    }
    let mut value: i128 = 0;
    for c in digits.chars() {
        let digit = (c as u8 - b'0') as i128;
        value = value.checked_mul(10)?.checked_add(digit)?;
    }
    Some(if negative { -value } else { value })
}

fn py_digit(c: char) -> Option<u8> {
    if c.is_ascii_digit() {
        return Some((c as u8) - b'0');
    }
    nd_digit(c)
}

fn nd_digit(c: char) -> Option<u8> {
    const BLOCKS: &[(u32, u32, u8)] = &[
        (0x30, 0x39, 0),
        (0x660, 0x669, 0),
        (0x6F0, 0x6F9, 0),
        (0x7C0, 0x7C9, 0),
        (0x966, 0x96F, 0),
        (0x9E6, 0x9EF, 0),
        (0xA66, 0xA6F, 0),
        (0xAE6, 0xAEF, 0),
        (0xB66, 0xB6F, 0),
        (0xBE6, 0xBEF, 0),
        (0xC66, 0xC6F, 0),
        (0xCE6, 0xCEF, 0),
        (0xD66, 0xD6F, 0),
        (0xDE6, 0xDEF, 0),
        (0xE50, 0xE59, 0),
        (0xED0, 0xED9, 0),
        (0xF20, 0xF29, 0),
        (0x1040, 0x1049, 0),
        (0x1090, 0x1099, 0),
        (0x17E0, 0x17E9, 0),
        (0x1810, 0x1819, 0),
        (0x1946, 0x194F, 0),
        (0x19D0, 0x19D9, 0),
        (0x1A80, 0x1A89, 0),
        (0x1A90, 0x1A99, 0),
        (0x1B50, 0x1B59, 0),
        (0x1BB0, 0x1BB9, 0),
        (0x1C40, 0x1C49, 0),
        (0x1C50, 0x1C59, 0),
        (0xA620, 0xA629, 0),
        (0xA8D0, 0xA8D9, 0),
        (0xA900, 0xA909, 0),
        (0xA9D0, 0xA9D9, 0),
        (0xA9F0, 0xA9F9, 0),
        (0xAA50, 0xAA59, 0),
        (0xABF0, 0xABF9, 0),
        (0xFF10, 0xFF19, 0),
        (0x104A0, 0x104A9, 0),
        (0x10D30, 0x10D39, 0),
        (0x10D40, 0x10D49, 0),
        (0x11066, 0x1106F, 0),
        (0x110F0, 0x110F9, 0),
        (0x11136, 0x1113F, 0),
        (0x111D0, 0x111D9, 0),
        (0x112F0, 0x112F9, 0),
        (0x11450, 0x11459, 0),
        (0x114D0, 0x114D9, 0),
        (0x11650, 0x11659, 0),
        (0x116C0, 0x116C9, 0),
        (0x116D0, 0x116E3, 0),
        (0x11730, 0x11739, 0),
        (0x118E0, 0x118E9, 0),
        (0x11950, 0x11959, 0),
        (0x11BF0, 0x11BF9, 0),
        (0x11C50, 0x11C59, 0),
        (0x11D50, 0x11D59, 0),
        (0x11DA0, 0x11DA9, 0),
        (0x11F50, 0x11F59, 0),
        (0x16130, 0x16139, 0),
        (0x16A60, 0x16A69, 0),
        (0x16AC0, 0x16AC9, 0),
        (0x16B50, 0x16B59, 0),
        (0x16D70, 0x16D79, 0),
        (0x1CCF0, 0x1CCF9, 0),
        (0x1D7CE, 0x1D7FF, 0),
        (0x1E140, 0x1E149, 0),
        (0x1E2F0, 0x1E2F9, 0),
        (0x1E4F0, 0x1E4F9, 0),
        (0x1E5F1, 0x1E5FA, 1),
        (0x1E950, 0x1E959, 0),
        (0x1FBF0, 0x1FBF9, 0),
    ];
    let code = c as u32;
    for (start, end, offset) in BLOCKS {
        if (*start..=*end).contains(&code) {
            let digit = (code - *start + u32::from(*offset)) % 10;
            return Some(digit as u8);
        }
    }
    None
}

fn py_int_of_value(value: &Value) -> Option<i128> {
    match value {
        Value::Null => None,
        Value::Bool(flag) => Some(i128::from(*flag)),
        Value::Number(number) => {
            if let Some(i) = number.as_i64() {
                Some(i128::from(i))
            } else if let Some(u) = number.as_u64() {
                Some(i128::from(u))
            } else if let Some(f) = number.as_f64() {
                if f.is_nan() || f.is_infinite() {
                    None
                } else {
                    Some(f.trunc() as i128)
                }
            } else {
                None
            }
        }
        Value::String(text) => py_int_string(text),
        _ => None,
    }
}

fn py_lower(text: &str) -> String {
    let mut lowered = String::with_capacity(text.len());
    for c in text.chars() {
        for lower in c.to_lowercase() {
            lowered.push(lower);
        }
    }
    lowered
}

fn object_get<'a>(value: &'a Value, key: &str) -> Option<&'a Value> {
    match value {
        Value::Object(map) => map.get(key),
        _ => None,
    }
}

/// Port of `normalize_for_match` (`src/utils/search_ranking.py:85`).
pub fn normalize_for_match(value: String) -> Result<String, String> {
    let lowered = py_strip(&py_lower(&value)).to_string();
    if lowered.is_empty() {
        return Ok(String::new());
    }
    Ok(py_strip(&non_alnum_re().replace_all(&lowered, " ")).to_string())
}

/// Port of `extract_game_name` (`src/utils/search_ranking.py:93`).
pub fn extract_game_name(game: Value) -> Result<String, String> {
    if !game.is_object() {
        return Ok(String::new());
    }
    for key in RESULT_NAME_KEYS {
        if let Some(Value::String(text)) = object_get(&game, key) {
            let name = py_strip(text).to_string();
            if !name.is_empty() {
                return Ok(name);
            }
        }
    }
    Ok(String::new())
}

/// Port of `extract_app_id` (`src/utils/search_ranking.py:106`).
pub fn extract_app_id(game: Value) -> Result<String, String> {
    if !game.is_object() {
        return Ok(String::new());
    }
    for key in RESULT_ID_KEYS {
        let Some(value) = object_get(&game, key) else {
            continue;
        };
        if value.is_null() {
            continue;
        }
        let app_id = py_strip(&py_str(value)).to_string();
        if !app_id.is_empty() {
            return Ok(app_id);
        }
    }
    Ok(String::new())
}

/// Port of `manifest_size` (`src/utils/search_ranking.py:120`).
pub fn manifest_size(game: Value) -> Result<i64, String> {
    if !game.is_object() {
        return Ok(0);
    }
    let raw = object_get(&game, "manifest_size")
        .cloned()
        .unwrap_or(Value::Null);
    let candidate = if py_truthy(&raw) { raw } else { Value::from(0) };
    Ok(match py_int_of_value(&candidate) {
        Some(value) => value.clamp(i64::MIN as i128, i64::MAX as i128) as i64,
        None => 0,
    })
}

/// Port of `is_blacklisted` (`src/utils/search_ranking.py:130`).
pub fn is_blacklisted(game_name: String) -> Result<bool, String> {
    Ok(blacklist_name_re().is_match(&py_lower(&game_name)))
}

/// Port of `is_blacklisted_result` (`src/utils/search_ranking.py:135`).
pub fn is_blacklisted_result(game: Value) -> Result<bool, String> {
    if !game.is_object() {
        return Ok(false);
    }
    for key in RESULT_FLAG_KEYS {
        if let Some(flag) = object_get(&game, key)
            && py_truthy(flag)
        {
            return Ok(true);
        }
    }

    let mut meta_parts: Vec<String> = Vec::new();
    for key in RESULT_META_KEYS {
        if let Some(Value::String(text)) = object_get(&game, key)
            && !text.is_empty()
        {
            meta_parts.push(py_lower(text));
        }
    }
    for key in RESULT_META_LIST_KEYS {
        let Some(value) = object_get(&game, key) else {
            continue;
        };
        match value {
            Value::String(text) => meta_parts.push(py_lower(text)),
            Value::Array(items) => {
                for item in items {
                    if !item.is_null() {
                        meta_parts.push(py_lower(&py_str(item)));
                    }
                }
            }
            _ => {}
        }
    }

    let meta_text = meta_parts.join(" ");
    if !meta_text.is_empty()
        && BLACKLIST_META_TOKENS
            .iter()
            .any(|token| meta_text.contains(token))
    {
        return Ok(true);
    }

    is_blacklisted(extract_game_name(game)?)
}

/// Port of `is_likely_media_variant` (`src/utils/search_ranking.py:166`).
pub fn is_likely_media_variant(game: Value) -> Result<bool, String> {
    let name = py_lower(&extract_game_name(game.clone())?);
    if name.is_empty() {
        return Ok(false);
    }
    let size = manifest_size(game)?;
    if size <= 0 {
        return Ok(false);
    }
    if size <= 5000 && language_variant_re().is_match(&name) {
        return Ok(true);
    }
    if size <= 2000 {
        for token in ["trailer", "short", "teaser", "turrets", "behind the scenes"] {
            if name.contains(token) {
                return Ok(true);
            }
        }
    }
    Ok(false)
}

/// Port of `relevance_score` (`src/utils/search_ranking.py:188`).
pub fn relevance_score(game: Value, query: String) -> Result<i64, String> {
    let name = extract_game_name(game.clone())?;
    if name.is_empty() {
        return Ok(-100000);
    }
    let normalized_name = normalize_for_match(name.clone())?;
    let normalized_query = normalize_for_match(query)?;
    if normalized_query.is_empty() {
        return Ok(0);
    }

    let mut score: i64 = 0;
    if normalized_name == normalized_query {
        score += 5000;
    }
    if normalized_name.starts_with(&normalized_query) {
        score += 2500;
    }
    if format!(" {normalized_name} ").contains(&format!(" {normalized_query} ")) {
        score += 1500;
    }

    let name_tokens: Vec<&str> = normalized_name.split_whitespace().collect();
    let query_tokens: Vec<&str> = normalized_query.split_whitespace().collect();
    let mut token_hits: i64 = 0;
    let mut prefix_hits: i64 = 0;
    for token in &query_tokens {
        if name_tokens.iter().any(|part| part == token) {
            token_hits += 1;
        } else if name_tokens.iter().any(|part| part.starts_with(token)) {
            prefix_hits += 1;
        }
    }
    score += token_hits * 350;
    score += prefix_hits * 120;
    let name_len = normalized_name.chars().count() as i64;
    let query_len = normalized_query.chars().count() as i64;
    score -= 700.min(0.max(name_len - query_len) * 5);

    let size = manifest_size(game)?;
    if size > 0 {
        let bonus = ((size as f64 + 1.0).log10() * 20.0) as i64;
        score += 120.min(bonus);
    }

    Ok(score)
}

/// Port of `relevance_sort_key` (`src/utils/search_ranking.py:228`).
pub fn relevance_sort_key(game: Value, query: String) -> Result<Value, String> {
    let score = relevance_score(game.clone(), query)?;
    let name = py_lower(&extract_game_name(game)?);
    Ok(serde_json::json!({"$tuple": [-score, name]}))
}

/// Port of `dedupe_results_by_name` (`src/utils/search_ranking.py:235`).
pub fn dedupe_results_by_name(games: Value) -> Result<Value, String> {
    let items: Vec<Value> = match games {
        Value::Array(items) => items,
        Value::Object(_) => Vec::new(),
        Value::String(_) => Vec::new(),
        Value::Null => return Err("TypeError: 'NoneType' object is not iterable".to_string()),
        Value::Bool(_) => {
            return Err("TypeError: 'bool' object is not iterable".to_string());
        }
        Value::Number(number) => {
            let kind = if number.is_i64() || number.is_u64() {
                "int"
            } else {
                "float"
            };
            return Err(format!("TypeError: '{kind}' object is not iterable"));
        }
    };
    let mut deduped: Vec<Value> = Vec::new();
    let mut seen: std::collections::HashSet<String> = std::collections::HashSet::new();
    for game in items {
        let normalized = normalize_for_match(extract_game_name(game.clone())?)?;
        if normalized.is_empty() || !seen.insert(normalized) {
            continue;
        }
        deduped.push(game);
    }
    Ok(Value::Array(deduped))
}

/// Port of `filter_and_rank_results` (`src/utils/search_ranking.py:248`).
///
/// `filter_blacklist` defaults to `False` in the source.
pub fn filter_and_rank_results(
    game_results: Value,
    query: String,
    filter_blacklist: bool,
) -> Result<Value, String> {
    let Value::Array(items) = game_results else {
        return Ok(serde_json::json!({"results": [], "raw_total": 0}));
    };
    let raw_total = items.len();

    let mut filtered: Vec<Value> = Vec::new();
    for item in items {
        if !item.is_object() {
            continue;
        }
        if filter_blacklist && is_blacklisted_result(item.clone())? {
            continue;
        }
        if let Some(flag) = object_get(&item, "manifest_available")
            && matches!(flag, Value::Bool(false))
        {
            continue;
        }
        filtered.push(item);
    }

    let mut keyed: Vec<((i64, String), Value)> = Vec::with_capacity(filtered.len());
    for item in filtered {
        let key_value = relevance_sort_key(item.clone(), query.clone())?;
        let key = match &key_value {
            Value::Object(map) => {
                let parts = map.get("$tuple").and_then(|v| v.as_array());
                let score = parts
                    .and_then(|p| p.first())
                    .and_then(|v| v.as_i64())
                    .unwrap_or(0);
                let name = parts
                    .and_then(|p| p.get(1))
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string();
                (score, name)
            }
            _ => (0, String::new()),
        };
        keyed.push((key, item));
    }
    keyed.sort_by(|left, right| left.0.cmp(&right.0));

    let ranked: Vec<Value> = keyed.into_iter().map(|(_, item)| item).collect();
    let deduped = dedupe_results_by_name(Value::Array(ranked))?;

    Ok(serde_json::json!({"results": deduped, "raw_total": raw_total}))
}
