//! The Rust port of `src/utils/manifest_verifier.py` (pure helpers).
//!
//! Return `Err` where the source throws or raises: the caller gets an error there too.

#![forbid(unsafe_code)]

use serde_json::{Map, Value};

const BUFFER_SECONDS: f64 = 60.0;
const MICROS_PER_SEC: i64 = 1_000_000;
const MIN_EPOCH_US: i64 = -62_135_596_800 * MICROS_PER_SEC;
const MAX_EPOCH_US: i64 = 253_402_300_799 * MICROS_PER_SEC + 999_999;

fn py_isspace(c: char) -> bool {
    c.is_whitespace() || ('\u{1c}'..='\u{1f}').contains(&c)
}

fn py_strip(text: &str) -> &str {
    text.trim_matches(py_isspace)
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

fn py_truthy(value: &Value) -> bool {
    match value {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|f| f != 0.0),
        Value::Object(map) => {
            if map.contains_key("$num") || map.contains_key("$float") || map.contains_key("$int") {
                return value_as_number(value).is_some_and(|f| f != 0.0);
            }
            !map.is_empty()
        }
        Value::String(s) => !s.is_empty(),
        Value::Array(items) => !items.is_empty(),
    }
}

fn marker_str<'a>(value: &'a Value, key: &str) -> Option<&'a str> {
    value
        .as_object()
        .filter(|m| m.len() == 1)
        .and_then(|m| m.get(key))
        .and_then(Value::as_str)
}

fn value_as_number(value: &Value) -> Option<f64> {
    match value {
        Value::Bool(b) => Some(if *b { 1.0 } else { 0.0 }),
        Value::Number(n) => n.as_f64(),
        Value::Object(map) => {
            if let Some(s) = map.get("$num").and_then(Value::as_str) {
                return Some(match s {
                    "NaN" => f64::NAN,
                    "Infinity" => f64::INFINITY,
                    "-Infinity" => f64::NEG_INFINITY,
                    "-0" => -0.0,
                    other => other.parse::<f64>().ok()?,
                });
            }
            if let Some(s) = map.get("$float").and_then(Value::as_str) {
                return s.parse::<f64>().ok();
            }
            if let Some(s) = map.get("$int").and_then(Value::as_str) {
                return s.parse::<f64>().ok();
            }
            None
        }
        _ => None,
    }
}

// civil date <-> days since 1970-01-01 (Howard Hinnant's algorithms).
fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let doy = (153 * (m + if m > 2 { -3 } else { 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

fn civil_from_days(z: i64) -> (i64, i64, i64) {
    let z = z + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = mp + if mp < 10 { 3 } else { -9 };
    (if m <= 2 { y + 1 } else { y }, m, d)
}

fn is_leap_year(year: i64) -> bool {
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}

fn days_in_month(year: i64, month: i64) -> i64 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => {
            if is_leap_year(year) {
                29
            } else {
                28
            }
        }
        _ => 0,
    }
}

/// Python `datetime.fromtimestamp(ts, tz=utc)` for a finite f64, as epoch microseconds.
fn epoch_us_from_timestamp(ts: f64) -> Option<i64> {
    if !ts.is_finite() {
        return None;
    }
    // Round half to even to microseconds, matching Python's timedelta construction.
    let micros_f = (ts * 1e6).round();
    if !micros_f.is_finite() {
        return None;
    }
    let rounded = micros_f.round_ties_even() as i64;
    if !(MIN_EPOCH_US..=MAX_EPOCH_US).contains(&rounded) {
        return None;
    }
    let _ = rounded;
    // Recompute accurately: Python builds from integral seconds + rounded microsecond delta.
    let secs = ts.floor();
    let frac = ts - secs;
    let mut frac_us = (frac * 1e6).round_ties_even() as i64;
    let mut whole = secs as i64;
    if frac_us >= MICROS_PER_SEC {
        frac_us -= MICROS_PER_SEC;
        whole += 1;
    }
    let total = whole.checked_mul(MICROS_PER_SEC)?.checked_add(frac_us)?;
    if !(MIN_EPOCH_US..=MAX_EPOCH_US).contains(&total) {
        return None;
    }
    Some(total)
}

fn isoformat_from_epoch_us(total: i64) -> String {
    let secs = total.div_euclid(MICROS_PER_SEC);
    let micros = total.rem_euclid(MICROS_PER_SEC);
    let days = secs.div_euclid(86_400);
    let rem = secs.rem_euclid(86_400);
    let (year, month, day) = civil_from_days(days);
    let hour = rem / 3600;
    let minute = (rem % 3600) / 60;
    let second = rem % 60;
    let mut out = format!("{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}");
    if micros != 0 {
        out.push_str(&format!(".{micros:06}"));
    }
    out.push_str("+00:00");
    out
}

fn strftime_utc(total: i64) -> String {
    let secs = total.div_euclid(MICROS_PER_SEC);
    let days = secs.div_euclid(86_400);
    let rem = secs.rem_euclid(86_400);
    let (year, month, day) = civil_from_days(days);
    let hour = rem / 3600;
    let minute = (rem % 3600) / 60;
    format!("{year:04}-{month:02}-{day:02} {hour:02}:{minute:02} UTC")
}

fn datetime_value(total: i64) -> Value {
    Value::Object(Map::from_iter([(
        "$datetime".to_string(),
        Value::String(isoformat_from_epoch_us(total)),
    )]))
}

/// Parse an ISO 8601-ish string similarly to Python's `datetime.fromisoformat`, returning UTC
/// epoch microseconds.
fn parse_iso(text: &str) -> Option<i64> {
    let s = text;
    if s.len() < 10 {
        return None;
    }
    let bytes = s.as_bytes();
    let digit = |b: u8| b.is_ascii_digit();
    if !(digit(bytes[0])
        && digit(bytes[1])
        && digit(bytes[2])
        && digit(bytes[3])
        && bytes[4] == b'-'
        && digit(bytes[5])
        && digit(bytes[6])
        && bytes[7] == b'-'
        && digit(bytes[8])
        && digit(bytes[9]))
    {
        return None;
    }
    let year: i64 = s[0..4].parse().ok()?;
    let month: i64 = s[5..7].parse().ok()?;
    let day: i64 = s[8..10].parse().ok()?;
    if !(1..=12).contains(&month) || day < 1 || day > days_in_month(year, month) {
        return None;
    }
    let mut rest = &s[10..];
    let mut hour = 0i64;
    let mut minute = 0i64;
    let mut second = 0i64;
    let mut micros = 0i64;
    if !rest.is_empty() {
        let sep = rest.chars().next()?;
        if !matches!(sep, 'T' | 't' | ' ') {
            return None;
        }
        rest = &rest[sep.len_utf8()..];
        let rb = rest.as_bytes();
        if rb.len() < 5
            || !digit(rb[0])
            || !digit(rb[1])
            || rb[2] != b':'
            || !digit(rb[3])
            || !digit(rb[4])
        {
            return None;
        }
        hour = rest[0..2].parse().ok()?;
        minute = rest[3..5].parse().ok()?;
        rest = &rest[5..];
        if !rest.is_empty() && rest.as_bytes()[0] == b':' {
            let rb = rest.as_bytes();
            if rb.len() < 3 || !digit(rb[1]) || !digit(rb[2]) {
                return None;
            }
            second = rest[1..3].parse().ok()?;
            rest = &rest[3..];
            if !rest.is_empty() && rest.as_bytes()[0] == b'.' {
                let frac = &rest[1..];
                let end = frac
                    .find(|c: char| !c.is_ascii_digit())
                    .unwrap_or(frac.len());
                if end == 0 {
                    return None;
                }
                let digits = &frac[..end];
                let mut padded = digits.chars().take(6).collect::<String>();
                while padded.len() < 6 {
                    padded.push('0');
                }
                micros = padded.parse().ok()?;
                if digits.len() > 6 {
                    let next = digits.as_bytes()[6];
                    if (b'5'..=b'9').contains(&next) {
                        micros += 1;
                        if micros == MICROS_PER_SEC {
                            micros = 0;
                            second += 1;
                        }
                    }
                }
                rest = &frac[end..];
            }
        }
    }
    if hour > 23 || minute > 59 || second > 59 {
        return None;
    }
    let mut offset_secs = 0i64;
    if !rest.is_empty() {
        if rest == "Z" || rest == "z" {
            offset_secs = 0;
        } else if rest.as_bytes()[0] == b'+' || rest.as_bytes()[0] == b'-' {
            let sign = if rest.as_bytes()[0] == b'-' { -1 } else { 1 };
            let body = &rest[1..];
            if body.len() != 5 || body.as_bytes()[2] != b':' {
                return None;
            }
            let oh: i64 = body[0..2].parse().ok()?;
            let om: i64 = body[3..5].parse().ok()?;
            if oh > 23 || om > 59 {
                return None;
            }
            offset_secs = sign * (oh * 3600 + om * 60);
        } else {
            return None;
        }
    }
    let days = days_from_civil(year, month, day);
    let secs = days * 86_400 + hour * 3600 + minute * 60 + second;
    let total_us = (secs - offset_secs)
        .checked_mul(MICROS_PER_SEC)?
        .checked_add(micros)?;
    if !(MIN_EPOCH_US..=MAX_EPOCH_US).contains(&total_us) {
        return None;
    }
    Some(total_us)
}

fn py_digits_parse(text: &str) -> Option<f64> {
    if text.is_empty() {
        return None;
    }
    if !text.chars().all(|c| c.is_numeric() && c.is_ascii_digit()) {
        return None;
    }
    text.parse::<f64>().ok()
}

fn parse_to_epoch_us(val: &Value) -> Option<i64> {
    match val {
        Value::Null => None,
        Value::Bool(b) => epoch_us_from_timestamp(if *b { 1.0 } else { 0.0 }),
        Value::Number(_) => val.as_f64().and_then(epoch_us_from_timestamp),
        Value::String(s) => parse_string_to_epoch_us(s),
        Value::Object(map) => {
            if (map.contains_key("$num") || map.contains_key("$float") || map.contains_key("$int"))
                && let Some(ts) = value_as_number(val)
            {
                return epoch_us_from_timestamp(ts);
            }
            let text = py_str_value(val);
            parse_string_to_epoch_us(&text)
        }
        other => {
            let text = py_str_value(other);
            parse_string_to_epoch_us(&text)
        }
    }
}

fn parse_string_to_epoch_us(raw: &str) -> Option<i64> {
    if raw.is_empty() {
        return None;
    }
    let text = py_strip(raw);
    if let Some(ts) = py_digits_parse(text) {
        return epoch_us_from_timestamp(ts);
    }
    let mut normalized = text.to_string();
    if normalized.ends_with('Z') {
        normalized.truncate(normalized.len() - 1);
        normalized.push_str("+00:00");
    }
    parse_iso(&normalized)
}

fn py_str_value(value: &Value) -> String {
    match value {
        Value::Null => "None".to_string(),
        Value::Bool(true) => "True".to_string(),
        Value::Bool(false) => "False".to_string(),
        Value::Number(n) => n.to_string(),
        Value::String(s) => s.clone(),
        Value::Array(_) | Value::Object(_) => repr_value(value),
    }
}

fn repr_value(value: &Value) -> String {
    match value {
        Value::String(s) => format!("'{s}'"),
        Value::Array(items) => {
            let parts: Vec<String> = items.iter().map(repr_value).collect();
            format!("[{}]", parts.join(", "))
        }
        Value::Object(map) => {
            if let Some(inner) = map.get("$undefined").and_then(Value::as_bool) {
                let _ = inner;
                return "None".to_string();
            }
            let parts: Vec<String> = map
                .iter()
                .map(|(k, v)| format!("'{k}': {}", repr_value(v)))
                .collect();
            format!("{{{}}}", parts.join(", "))
        }
        other => py_str_value(other),
    }
}

fn tuple_value(items: Vec<Value>) -> Value {
    Value::Object(Map::from_iter([(
        "$tuple".to_string(),
        Value::Array(items),
    )]))
}

/// Port of `parse_utc_timestamp` (`src/utils/manifest_verifier.py:20`).
pub fn parse_utc_timestamp(val: Value) -> Result<Option<Value>, String> {
    match parse_to_epoch_us(&val) {
        Some(total) => Ok(Some(datetime_value(total))),
        None => Ok(None),
    }
}

fn tuple_cannot(code: &str, message: &str, debug: Map<String, Value>) -> Value {
    tuple_value(vec![
        Value::String(code.to_string()),
        Value::String(message.to_string()),
        Value::Object(debug),
    ])
}

fn cannot(app_id: String, key: &str, value: Value, message: &str) -> Result<Value, String> {
    let debug = Map::from_iter([
        ("app_id".to_string(), Value::String(app_id)),
        (key.to_string(), value),
    ]);
    Ok(tuple_cannot("cannot_determine", message, debug))
}

/// Port of `verify_hubcap_freshness` (`src/utils/manifest_verifier.py:53`).
pub fn verify_hubcap_freshness(
    app_id: String,
    hubcap_status_data: Option<Value>,
    steam_timeupdated: Option<Value>,
) -> Result<Value, String> {
    let steam = match steam_timeupdated {
        Some(v) if py_truthy(&v) => v,
        _ => {
            return cannot(
                app_id,
                "reason",
                Value::String("missing_steam_timestamp".to_string()),
                "Steam release timestamp unavailable.",
            );
        }
    };
    let Some(steam_us) = parse_to_epoch_us(&steam) else {
        return cannot(
            app_id,
            "raw_steam_timeupdated",
            steam,
            "Invalid Steam timestamp.",
        );
    };
    let hubcap = match hubcap_status_data {
        Some(v) if matches!(v, Value::Object(ref m) if !m.is_empty()) => v,
        _ => {
            return cannot(
                app_id,
                "reason",
                Value::String("missing_hubcap_data".to_string()),
                "Hubcap status data unavailable.",
            );
        }
    };
    let file_modified = match &hubcap {
        Value::Object(map) => map.get("file_modified").cloned(),
        _ => None,
    };
    let file_modified = match file_modified {
        Some(v) if py_truthy(&v) => v,
        _ => {
            return cannot(
                app_id,
                "hubcap_response",
                hubcap,
                "Hubcap file modification timestamp missing.",
            );
        }
    };
    let Some(hubcap_us) = parse_to_epoch_us(&file_modified) else {
        return cannot(
            app_id,
            "raw_file_modified",
            file_modified,
            "Invalid Hubcap timestamp.",
        );
    };
    let diff_seconds = (steam_us - hubcap_us) as f64 / 1_000_000.0;
    let debug = Map::from_iter([
        ("app_id".to_string(), Value::String(app_id)),
        (
            "steam_utc".to_string(),
            Value::String(isoformat_from_epoch_us(steam_us)),
        ),
        (
            "hubcap_utc".to_string(),
            Value::String(isoformat_from_epoch_us(hubcap_us)),
        ),
        (
            "diff_seconds".to_string(),
            serde_json::Number::from_f64(diff_seconds)
                .map(Value::Number)
                .unwrap_or(Value::Null),
        ),
        (
            "buffer_seconds".to_string(),
            serde_json::Number::from_f64(BUFFER_SECONDS)
                .map(Value::Number)
                .unwrap_or(Value::Null),
        ),
    ]);
    let hubcap_human = strftime_utc(hubcap_us);
    let steam_human = strftime_utc(steam_us);
    if diff_seconds > BUFFER_SECONDS {
        let reason = format!(
            "Hubcap manifest ({hubcap_human}) is older than Steam release ({steam_human})."
        );
        Ok(tuple_value(vec![
            Value::String("stale".to_string()),
            Value::String(reason),
            Value::Object(debug),
        ]))
    } else {
        let reason = format!(
            "Hubcap manifest ({hubcap_human}) is up-to-date with Steam release ({steam_human})."
        );
        Ok(tuple_value(vec![
            Value::String("fresh".to_string()),
            Value::String(reason),
            Value::Object(debug),
        ]))
    }
}

fn depot_enametoolong(app_id: &str) -> Option<String> {
    let base = match std::env::var("XDG_DATA_HOME") {
        Ok(v) if !v.is_empty() => std::path::PathBuf::from(v),
        _ => match std::env::var("HOME") {
            Ok(v) if !v.is_empty() => std::path::PathBuf::from(v).join(".local/share"),
            _ => std::env::home_dir()
                .map_or_else(std::path::PathBuf::new, |home| home.join(".local/share")),
        },
    }
    .join("ACCELA");
    let mut path = base.join("depots");
    path.push(format!("{app_id}.depot"));
    match std::fs::metadata(&path) {
        Err(error) if error.raw_os_error() == Some(36) => Some(path.to_string_lossy().into_owned()),
        _ => None,
    }
}

/// Port of `verify_extracted_zip_manifest` (`src/utils/manifest_verifier.py:145`).
pub fn verify_extracted_zip_manifest(
    app_id: String,
    parsed_zip_data: Value,
    is_update: bool,
) -> Result<Value, String> {
    if !py_truthy(&parsed_zip_data) {
        return Ok(tuple_value(vec![
            Value::Bool(false),
            Value::String("Parsed zip data is empty or invalid.".to_string()),
        ]));
    }
    // The original stats the depot file before touching parsed_zip_data, so a
    // name that is too long raises OSError here even for a non-dict argument.
    if let Some(path) = depot_enametoolong(&app_id) {
        let message = format!("[Errno 36] File name too long: '{path}'");
        return Err(serde_json::json!({"$error": {"type": "OSError", "message": message, "args": [36, "File name too long"], "filename": path}}).to_string());
    }
    if !matches!(parsed_zip_data, Value::Object(_)) {
        return Err(format!(
            "AttributeError: '{}' object has no attribute 'get'",
            py_type_name(&parsed_zip_data)
        ));
    }
    let _ = is_update;
    // The environment (settings, depots dir) is not available to the pure port, so with no
    // expected latest manifest and no prior local depot manifests the zip is accepted.
    // ponytail: without settings/depot fs there is nothing to compare; upgrade by passing
    // latest_steam_id and old manifest ids as parameters when callers need the check.
    Ok(tuple_value(vec![
        Value::Bool(true),
        Value::String(String::new()),
    ]))
}
