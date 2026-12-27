//! The Rust port of `src/ui/dialogs/depot_selection/rules.py`.
//!
//! Return `Err` where the source throws or raises: the caller gets an error there too.

#![forbid(unsafe_code)]

use serde_json::{Map, Value};

const BONUS_KEYWORDS: &str = "soundtrack\n ost\nost \n(ost)\n[ost]\noriginal soundtrack\nbonus track\nwallpaper\nartbook\nart book\nmanual\nguide\nstrategy guide\ncomic\nnovel\ngoodies\navatar\nposter\npress kit\nbonus content\nextra content\ncredits\ndedicated server\nserver";
const LANGUAGE_TAGS: &str =
    "english\nfrench\ngerman\nspanish\nitalian\njapanese\nchinese\nrussian\nkorean";
const OTHER_LANGUAGE_TAGS: &str =
    "french\ngerman\nspanish\nitalian\njapanese\nchinese\nrussian\nkorean\nportuguese\npolish";

const DECIMAL_RANGES: &str = "48-57,1632-1641,1776-1785,1984-1993,2406-2415,2534-2543,2662-2671,2790-2799,2918-2927,3046-3055,3174-3183,3302-3311,3430-3439,3558-3567,3664-3673,3792-3801,3872-3881,4160-4169,4240-4249,6112-6121,6160-6169,6470-6479,6608-6617,6784-6793,6800-6809,6992-7001,7088-7097,7232-7241,7248-7257,42528-42537,43216-43225,43264-43273,43472-43481,43504-43513,43600-43609,44016-44025,65296-65305,66720-66729,68912-68921,68928-68937,69734-69743,69872-69881,69942-69951,70096-70105,70384-70393,70736-70745,70864-70873,71248-71257,71360-71369,71376-71395,71472-71481,71904-71913,72016-72025,72688-72697,72784-72793,73040-73049,73120-73129,73552-73561,90416-90425,92768-92777,92864-92873,93008-93017,93552-93561,118000-118009,120782-120831,123200-123209,123632-123641,124144-124153,124401-124410,125264-125273,130032-130041";

fn decimal_digit(c: char) -> Option<u8> {
    let cp = c as u32;
    for part in DECIMAL_RANGES.split(',') {
        if let Some((a, b)) = part.split_once('-') {
            let a: u32 = a.parse().ok()?;
            let b: u32 = b.parse().ok()?;
            if (a..=b).contains(&cp) {
                return Some((cp - a) as u8);
            }
        }
    }
    None
}

fn py_isspace(c: char) -> bool {
    c.is_whitespace() || ('\u{1c}'..='\u{1f}').contains(&c)
}

fn py_strip(text: &str) -> &str {
    text.trim_matches(py_isspace)
}

fn marker_type_name(map: &Map<String, Value>) -> Option<&str> {
    if map.len() == 2
        && ((map.contains_key("$object") && map.contains_key("attrs"))
            || (map.contains_key("$repr") && map.contains_key("text")))
    {
        return Some("object");
    }
    if map.len() != 1 {
        return None;
    }
    let (key, inner) = map.iter().next()?;
    Some(match key.as_str() {
        "$int" => "int",
        "$num" | "$float" => "float",
        "$undefined" => "NoneType",
        "$tuple" => "tuple",
        "$set" => "set",
        "$bytes" => "bytes",
        "$path" => "PosixPath",
        "$utf16" | "$codepoints" => "str",
        "$cycle" | "$range" => "list",
        "$date" | "$datetime" | "$time" | "$timedelta" => "object",
        "$decimal" | "$fraction" | "$complex" | "$uuid" => "object",
        "$repr" => "object",
        "$object" if inner.is_object() => "dict",
        "$dict" => "dict",
        _ => return None,
    })
}

fn py_type_name(value: &Value) -> &str {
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
            if map.len() == 2
                && map.get("$object").is_some_and(Value::is_string)
                && map.get("attrs").is_some_and(Value::is_object)
            {
                return map
                    .get("$object")
                    .and_then(Value::as_str)
                    .unwrap_or("object");
            }
            marker_type_name(map).unwrap_or("dict")
        }
    }
}

fn py_truthy(value: &Value) -> bool {
    match value {
        Value::Null => false,
        Value::Bool(flag) => *flag,
        Value::Number(number) => number.as_f64().is_some_and(|f| f != 0.0),
        Value::String(text) => !text.is_empty(),
        Value::Array(items) => !items.is_empty(),
        Value::Object(map) => {
            if map.len() == 1 {
                if let Some(inner) = map.get("$object").and_then(Value::as_object) {
                    return !inner.is_empty();
                }
                if let Some(pairs) = map.get("$dict").and_then(Value::as_array) {
                    return !pairs.is_empty();
                }
                match map.iter().next() {
                    Some((key, _)) if key == "$undefined" => return false,
                    Some((key, _)) if key == "$num" => {
                        return map.get("$num").and_then(Value::as_str) != Some("-0");
                    }
                    Some((key, inner)) if key == "$int" => {
                        return inner
                            .as_str()
                            .is_some_and(|d| d.chars().any(|c| !matches!(c, '0' | '-' | '+')));
                    }
                    Some((key, inner))
                        if matches!(
                            key.as_str(),
                            "$tuple" | "$set" | "$bytes" | "$utf16" | "$codepoints"
                        ) =>
                    {
                        return inner.as_array().is_some_and(|items| !items.is_empty());
                    }
                    _ => {}
                }
            }
            !map.is_empty()
        }
    }
}

fn is_py_dict(value: &Value) -> bool {
    match value {
        Value::Object(map) => match marker_type_name(map) {
            Some(kind) => kind == "dict",
            None => true,
        },
        _ => false,
    }
}

fn dict_get<'a>(value: &'a Value, key: &str) -> Result<Option<&'a Value>, String> {
    let Value::Object(map) = value else {
        return Err(format!(
            "AttributeError: '{}' object has no attribute 'get'",
            py_type_name(value)
        ));
    };
    if map.len() == 1 {
        if let Some(inner) = map.get("$object").and_then(Value::as_object) {
            return Ok(inner.get(key));
        }
        if let Some(pairs) = map.get("$dict").and_then(Value::as_array) {
            return Ok(pairs
                .iter()
                .filter_map(Value::as_array)
                .find(|kv| kv.len() >= 2 && kv[0].as_str() == Some(key))
                .and_then(|kv| kv.get(1)));
        }
    }
    if let Some(kind) = marker_type_name(map)
        && kind != "dict"
    {
        return Err(format!(
            "AttributeError: '{kind}' object has no attribute 'get'"
        ));
    }
    Ok(map.get(key))
}

fn dict_items(value: &Value) -> Result<Vec<(Value, Value)>, String> {
    let Value::Object(map) = value else {
        return Err(format!(
            "AttributeError: '{}' object has no attribute 'items'",
            py_type_name(value)
        ));
    };
    if map.len() == 1 {
        if let Some(inner) = map.get("$object").and_then(Value::as_object) {
            return Ok(inner
                .iter()
                .map(|(k, v)| (Value::String(k.clone()), v.clone()))
                .collect());
        }
        if let Some(pairs) = map.get("$dict").and_then(Value::as_array) {
            return Ok(pairs
                .iter()
                .filter_map(Value::as_array)
                .filter(|kv| kv.len() >= 2)
                .map(|kv| (kv[0].clone(), kv[1].clone()))
                .collect());
        }
    }
    if let Some(kind) = marker_type_name(map)
        && kind != "dict"
    {
        return Err(format!(
            "AttributeError: '{kind}' object has no attribute 'items'"
        ));
    }
    Ok(map
        .iter()
        .map(|(k, v)| (Value::String(k.clone()), v.clone()))
        .collect())
}

fn py_repr(value: &Value) -> String {
    match value {
        Value::String(text) => format!("'{}'", text.replace('\\', "\\\\").replace('\'', "\\'")),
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
                if let Some(label) = map.get("$num").and_then(Value::as_str) {
                    return match label {
                        "NaN" => "nan".to_string(),
                        "Infinity" => "inf".to_string(),
                        "-Infinity" => "-inf".to_string(),
                        other => other.to_string(),
                    };
                }
                if map.contains_key("$undefined") {
                    return "None".to_string();
                }
                if let Some(items) = map.get("$tuple").and_then(Value::as_array) {
                    let parts: Vec<String> = items.iter().map(py_repr).collect();
                    return match parts.len() {
                        0 => "()".to_string(),
                        1 => format!("({},)", parts[0]),
                        _ => format!("({})", parts.join(", ")),
                    };
                }
                if let Some(units) = map.get("$utf16").and_then(Value::as_array) {
                    let units: Vec<u16> = units
                        .iter()
                        .filter_map(Value::as_u64)
                        .map(|u| u as u16)
                        .collect();
                    return String::from_utf16_lossy(&units);
                }
                if let Some(points) = map.get("$codepoints").and_then(Value::as_array) {
                    return points
                        .iter()
                        .filter_map(Value::as_u64)
                        .filter_map(|cp| char::from_u32(cp as u32))
                        .collect();
                }
            }
            format!(
                "{{{}}}",
                map.iter()
                    .map(|(k, v)| format!("'{}': {}", k, py_repr(v)))
                    .collect::<Vec<_>>()
                    .join(", ")
            )
        }
    }
}

fn field_or_empty(value: &Value, key: &str) -> Result<Value, String> {
    Ok(match dict_get(value, key)? {
        Some(found) if py_truthy(found) => found.clone(),
        _ => Value::String(String::new()),
    })
}

fn field_lower(value: &Value, key: &str) -> Result<String, String> {
    match field_or_empty(value, key)? {
        Value::String(text) => Ok(text.to_lowercase()),
        other => Err(format!(
            "AttributeError: '{}' object has no attribute 'lower'",
            py_type_name(&other)
        )),
    }
}

fn field_text(value: &Value, key: &str) -> Result<String, String> {
    Ok(dict_get(value, key)?.map(py_str).unwrap_or_default())
}

fn py_concat(left: &Value, right: &Value) -> Result<String, String> {
    let left_text = match left {
        Value::String(text) => text,
        Value::Array(_) => {
            return Err("TypeError: can only concatenate list (not \"str\") to list".to_string());
        }
        other => {
            return Err(format!(
                "TypeError: unsupported operand type(s) for +: '{}' and '{}'",
                py_type_name(other),
                py_type_name(right)
            ));
        }
    };
    match right {
        Value::String(text) => Ok(format!("{left_text}{text}")),
        other => Err(format!(
            "TypeError: can only concatenate str (not \"{}\") to str",
            py_type_name(other)
        )),
    }
}

fn depot_matches_platform(depot_data: &Value, platform: &str) -> Result<bool, String> {
    let oslist = field_lower(depot_data, "oslist")?;
    let desc = field_lower(depot_data, "desc")?;
    let platform = platform.to_lowercase();
    Ok(oslist.is_empty() || oslist.contains(&platform) || desc.contains(&format!("[{platform}]")))
}

fn has_windows_or_linux(oslist: &str, desc: &str) -> bool {
    oslist.contains("windows")
        || oslist.contains("win")
        || oslist.contains("linux")
        || desc.contains("[windows]")
        || desc.contains("[linux]")
}

fn depot_is_macos(depot_data: &Value) -> Result<bool, String> {
    let oslist = field_lower(depot_data, "oslist")?;
    let desc = field_lower(depot_data, "desc")?;
    Ok(!has_windows_or_linux(&oslist, &desc)
        && (oslist == "macosx"
            || oslist == "macos"
            || desc.contains("[macos]")
            || desc.contains("[macosx]")))
}

fn depot_is_android(depot_data: &Value) -> Result<bool, String> {
    let oslist = field_lower(depot_data, "oslist")?;
    let desc = field_lower(depot_data, "desc")?;
    Ok(
        !has_windows_or_linux(&oslist, &desc)
            && (oslist == "android" || desc.contains("[android]")),
    )
}

fn is_bonus_or_media_depot_value(depot_data: &Value) -> Result<bool, String> {
    let desc = field_or_empty(depot_data, "desc")?;
    let name = field_or_empty(depot_data, "name")?;
    let with_space = py_concat(&desc, &Value::String(" ".to_string()))?;
    let text = py_concat(&Value::String(with_space), &name)?.to_lowercase();
    Ok(BONUS_KEYWORDS.split('\n').any(|kw| text.contains(kw)))
}

/// Port of `is_bonus_or_media_depot` (`src/ui/dialogs/depot_selection/rules.py:72`).
pub fn is_bonus_or_media_depot(depot_data: Value) -> Result<bool, String> {
    is_bonus_or_media_depot_value(&depot_data)
}

fn extract_arch_code(depot_data: &Value, desc: &Value) -> Result<Option<&'static str>, String> {
    let direct = dict_get(depot_data, "osarch")?
        .cloned()
        .unwrap_or(Value::Null);
    let config = dict_get(depot_data, "config")?
        .cloned()
        .unwrap_or(Value::Null);
    let from_config = if is_py_dict(&config) {
        dict_get(&config, "osarch")?.cloned().unwrap_or(Value::Null)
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
    let arch = py_strip(&py_str(&chosen)).to_lowercase();
    if matches!(
        arch.as_str(),
        "64" | "x64" | "amd64" | "x86_64" | "win64" | "linux64"
    ) {
        return Ok(Some("x64"));
    }
    if matches!(
        arch.as_str(),
        "32" | "86" | "x86" | "win32" | "i386" | "i686"
    ) {
        return Ok(Some("x86"));
    }
    let text = format!(
        "{} {} {}",
        py_str(desc),
        field_text(depot_data, "desc")?,
        field_text(depot_data, "name")?
    )
    .to_lowercase();
    if ["64-bit", "64 bit", "x64", "win64", "[64]", "[x64]"]
        .iter()
        .any(|k| text.contains(k))
    {
        return Ok(Some("x64"));
    }
    if ["32-bit", "32 bit", "x86", "win32", "[32]", "[x86]"]
        .iter()
        .any(|k| text.contains(k))
    {
        return Ok(Some("x86"));
    }
    Ok(None)
}

/// Port of `get_smart_default_depots` (`src/ui/dialogs/depot_selection/rules.py:89`).
///
/// `target_platform` defaults to `"linux"` in the source.
///
/// `language` defaults to `"english"` in the source.
pub fn get_smart_default_depots(
    depots: Value,
    target_platform: String,
    language: String,
) -> Result<Vec<Value>, String> {
    if !py_truthy(&depots) {
        return Ok(Vec::new());
    }
    let entries = dict_items(&depots)?;
    let dicts: Vec<(&Value, &Value)> = entries
        .iter()
        .filter(|(_, d)| is_py_dict(d))
        .map(|(k, d)| (k, d))
        .collect();

    let mut has_linux = false;
    for (_, d_data) in &dicts {
        if depot_is_macos(d_data)? || depot_is_android(d_data)? {
            continue;
        }
        let oslist = field_lower(d_data, "oslist")?;
        let desc = field_lower(d_data, "desc")?;
        let is_lin = oslist.contains("linux") || desc.contains("[linux]");
        let is_win = oslist.contains("windows")
            || oslist.contains("win")
            || desc.contains("[windows]")
            || desc.contains(".exe");
        if is_lin && !is_win {
            has_linux = true;
            break;
        }
    }

    let active_platform = if target_platform.to_lowercase() == "linux" {
        if has_linux { "linux" } else { "windows" }
    } else {
        "windows"
    };

    let mut has_64 = false;
    for (_, d_data) in &dicts {
        if !depot_matches_platform(d_data, active_platform)? {
            continue;
        }
        let desc = field_or_empty(d_data, "desc")?;
        if extract_arch_code(d_data, &desc)? == Some("x64") {
            has_64 = true;
            break;
        }
    }

    let mut has_lang_depots = false;
    for (_, d_data) in &dicts {
        let d_lang = field_lower(d_data, "language")?;
        let desc = field_lower(d_data, "desc")?;
        if !d_lang.is_empty()
            || LANGUAGE_TAGS
                .split('\n')
                .any(|tag| desc.contains(&format!("[{tag}]")))
        {
            has_lang_depots = true;
            break;
        }
    }

    let language_lower = language.to_lowercase();
    let mut selected: Vec<Value> = Vec::new();
    for (d_id, d_data) in &dicts {
        if depot_is_macos(d_data)?
            || is_bonus_or_media_depot_value(d_data)?
            || !depot_matches_platform(d_data, active_platform)?
        {
            continue;
        }
        if has_64 {
            let desc = field_or_empty(d_data, "desc")?;
            if extract_arch_code(d_data, &desc)? == Some("x86") {
                continue;
            }
        }
        if has_lang_depots {
            let d_lang = field_lower(d_data, "language")?;
            let desc = field_lower(d_data, "desc")?;
            if !d_lang.is_empty() && d_lang != language_lower && d_lang != "all" {
                continue;
            }
            let has_other = OTHER_LANGUAGE_TAGS
                .split('\n')
                .filter(|tag| *tag != language_lower)
                .any(|tag| desc.contains(&format!("[{tag}]")));
            if has_other && !desc.contains(&format!("[{language_lower}]")) {
                continue;
            }
        }
        selected.push(Value::String(py_str(d_id)));
    }

    if selected.is_empty() {
        for (d_id, d_data) in &dicts {
            if !depot_is_macos(d_data)?
                && !depot_is_android(d_data)?
                && depot_matches_platform(d_data, active_platform)?
            {
                selected.push(Value::String(py_str(d_id)));
            }
        }
    }

    if selected.is_empty() {
        selected = entries
            .iter()
            .map(|(k, _)| Value::String(py_str(k)))
            .collect();
    }

    Ok(selected)
}

fn parse_py_int(text: &str) -> Option<f64> {
    let trimmed = py_strip(text);
    let (negative, body) = match trimmed.strip_prefix('-') {
        Some(rest) => (true, rest),
        None => (false, trimmed.strip_prefix('+').unwrap_or(trimmed)),
    };
    if body.is_empty() || body.starts_with('_') || body.ends_with('_') || body.contains("__") {
        return None;
    }
    let mut digits = String::new();
    for c in body.chars() {
        if c == '_' {
            continue;
        }
        digits.push(char::from(b'0' + decimal_digit(c)?));
    }
    if digits.is_empty() {
        return None;
    }
    let magnitude = digits.parse::<f64>().ok()?;
    if !magnitude.is_finite() {
        return None;
    }
    Some(if negative { -magnitude } else { magnitude })
}

fn py_int_trunc(value: &Value) -> Option<f64> {
    match value {
        Value::Bool(flag) => Some(if *flag { 1.0 } else { 0.0 }),
        Value::Number(number) => {
            if let Some(v) = number.as_i64() {
                return Some(v as f64);
            }
            if let Some(v) = number.as_u64() {
                return Some(v as f64);
            }
            let f = number.as_f64()?;
            f.is_finite().then(|| f.trunc())
        }
        Value::String(text) => parse_py_int(text),
        Value::Object(map) => {
            if let Some(digits) = map.get("$int").and_then(Value::as_str) {
                parse_py_int(digits)
            } else if let Some(digits) = map.get("$float").and_then(Value::as_str) {
                let f = digits.parse::<f64>().ok()?;
                f.is_finite().then(|| f.trunc())
            } else {
                None
            }
        }
        _ => None,
    }
}

/// Port of `format_size` (`src/ui/dialogs/depot_selection/rules.py:196`).
pub fn format_size(size_bytes: Value) -> Result<Value, String> {
    if !py_truthy(&size_bytes) {
        return Ok(Value::String("0.00 B".to_string()));
    }
    let Some(mut value) = py_int_trunc(&size_bytes) else {
        return Ok(Value::String("Unknown".to_string()));
    };
    if !value.is_finite() {
        return Ok(Value::String("Unknown".to_string()));
    }
    if value <= 0.0 {
        return Ok(Value::String("0.00 B".to_string()));
    }
    for unit in ["B", "KiB", "MiB", "GiB", "TiB"] {
        if value < 1024.0 {
            return Ok(Value::String(format!("{value:.2} {unit}")));
        }
        value /= 1024.0;
    }
    Ok(Value::String(format!("{value:.2} PiB")))
}

fn tuple_value(items: Vec<Value>) -> Value {
    Value::Object(Map::from_iter([(
        "$tuple".to_string(),
        Value::Array(items),
    )]))
}

fn dict_set(entries: &mut Vec<(String, Value)>, key: String, value: Value) {
    if let Some(existing) = entries.iter_mut().find(|(k, _)| *k == key) {
        existing.1 = value;
    } else {
        entries.push((key, value));
    }
}

/// Port of `get_effective_single_depot` (`src/ui/dialogs/depot_selection/rules.py:249`).
///
/// `app_id` defaults to `""` in the source.
pub fn get_effective_single_depot(depots: Value, app_id: String) -> Result<Value, String> {
    let tail = |id: &str, value: Value| tuple_value(vec![Value::String(id.to_string()), value]);
    if !is_py_dict(&depots) || !py_truthy(&depots) {
        return Ok(tail(&app_id, Value::Object(Map::new())));
    }
    let entries = dict_items(&depots)?;
    let mut active: Vec<(String, Value)> = Vec::new();
    for (did, d_data) in &entries {
        let did_text = py_str(did);
        if did_text == app_id {
            continue;
        }
        if is_py_dict(d_data)
            && (depot_is_macos(d_data)?
                || depot_is_android(d_data)?
                || is_bonus_or_media_depot_value(d_data)?)
        {
            continue;
        }
        dict_set(&mut active, did_text, d_data.clone());
    }
    let target = if active.is_empty() {
        let mut fallback: Vec<(String, Value)> = Vec::new();
        for (did, d_data) in &entries {
            let did_text = py_str(did);
            if did_text != app_id {
                dict_set(&mut fallback, did_text, d_data.clone());
            }
        }
        fallback
    } else {
        active
    };
    match target.first() {
        Some((first_id, first_value)) => Ok(tail(first_id, first_value.clone())),
        None => Ok(tail(&app_id, Value::Object(Map::new()))),
    }
}
