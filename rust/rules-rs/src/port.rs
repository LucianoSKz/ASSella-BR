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

fn py_strip(text: &str) -> &str {
    text.trim_matches(|c: char| c.is_whitespace() || ('\u{1c}'..='\u{1f}').contains(&c))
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
    Ok(dict_get(value, key)?
        .filter(|f| py_truthy(f))
        .cloned()
        .unwrap_or(Value::String(String::new())))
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
    if matches!(left, Value::Array(_)) {
        return Err("TypeError: can only concatenate list (not \"str\") to list".to_string());
    }
    let Value::String(left_text) = left else {
        return Err(format!(
            "TypeError: unsupported operand type(s) for +: '{}' and '{}'",
            py_type_name(left),
            py_type_name(right)
        ));
    };
    let Value::String(right_text) = right else {
        return Err(format!(
            "TypeError: can only concatenate str (not \"{}\") to str",
            py_type_name(right)
        ));
    };
    Ok(format!("{left_text}{right_text}"))
}

// --- `utils/depot_platforms.py` (inlined, pure) -------------------------------

const ALL_PLATFORMS: [&str; 4] = ["windows", "linux", "macos", "android"];
const _ALL_WORDS: &str = "all multi shared common crossplatform cross-platform";
const _DECK_WORDS: &str = "deck steamdeck steam_deck steam-deck";

fn platform_alias(token: &str) -> Option<&'static str> {
    Some(match token {
        "windows" | "win" | "win32" | "win64" => "windows",
        "linux" | "linux32" | "linux64" => "linux",
        "macos" | "macosx" | "mac" | "osx" | "apple" | "darwin" => "macos",
        "android" => "android",
        _ => return None,
    })
}

fn tokens(text: &Value) -> Vec<String> {
    let lower = py_str(text).to_lowercase();
    lower
        .split(|c: char| {
            !(c.is_ascii_lowercase() || c.is_ascii_digit() || matches!(c, '_' | '+' | '-'))
        })
        .filter(|t| !t.is_empty())
        .flat_map(|t| t.split('+').filter(|p| !p.is_empty()).map(str::to_string))
        .collect()
}

fn has_word(toks: &[String], words: &str) -> bool {
    toks.iter().any(|t| words.split(' ').any(|w| w == t))
}

fn aliases(toks: &[String]) -> Vec<&'static str> {
    let mut found = Vec::new();
    for t in toks {
        if let Some(p) = platform_alias(t)
            && !found.contains(&p)
        {
            found.push(p);
        }
    }
    found
}

fn ordered(found: &[&'static str]) -> Vec<&'static str> {
    ALL_PLATFORMS
        .iter()
        .copied()
        .filter(|p| found.contains(p))
        .collect()
}

fn oslist_text(data: &Value) -> (String, bool) {
    let cfg = data.get("config").filter(|c| is_py_dict(c));
    let raw = [
        data.get("oslist"),
        cfg.and_then(|c| c.get("oslist")),
        cfg.and_then(|c| c.get("os")),
        data.get("os"),
    ]
    .into_iter()
    .flatten()
    .find(|r| !matches!(r, Value::String(s) if py_strip(s).is_empty()));
    let Some(raw) = raw else {
        return (String::new(), false);
    };
    if let Value::Array(items) = raw {
        let joined = items.iter().map(py_str).collect::<Vec<_>>().join(",");
        let present = !py_strip(&joined).is_empty();
        return (joined, present);
    }
    let text = py_str(raw);
    let present = !py_strip(&text).is_empty();
    (text, present)
}

fn is_steamdeck_depot(data: &Value) -> bool {
    let cfg = data.get("config").filter(|c| is_py_dict(c));
    let flags = [data.get("steamdeck"), cfg.and_then(|c| c.get("steamdeck"))];
    if flags.into_iter().flatten().any(|v| {
        matches!(v, Value::Bool(true))
            || v.as_str()
                .is_some_and(|s| matches!(s.trim().to_lowercase().as_str(), "1" | "true" | "yes"))
            || v.as_i64() == Some(1)
    }) {
        return true;
    }
    let text: String = ["oslist", "desc", "name"]
        .iter()
        .map(|k| {
            data.get(*k)
                .filter(|v| py_truthy(v))
                .map(py_str)
                .unwrap_or_default()
        })
        .collect::<Vec<_>>()
        .join(" ");
    has_word(&tokens(&Value::String(text.clone())), _DECK_WORDS)
        || text.to_lowercase().replace('-', " ").contains("steam deck")
}

fn fallback_platforms(data: &Value) -> Vec<&'static str> {
    let get = |k: &str| {
        data.get(k)
            .filter(|v| py_truthy(v))
            .map(py_str)
            .unwrap_or_default()
    };
    let text = format!("{} {}", get("desc"), get("name"));
    let mut found = aliases(&tokens(&Value::String(text.clone())));
    if text.to_lowercase().contains(".exe") && !found.contains(&"windows") {
        found.push("windows");
    }
    if !found.is_empty() {
        return ordered(&found);
    }
    if is_steamdeck_depot(data) {
        vec!["linux"]
    } else {
        Vec::new()
    }
}

fn platforms_for_depot_value(data: &Value) -> Result<Vec<&'static str>, String> {
    if !is_py_dict(data) {
        return Ok(ALL_PLATFORMS.to_vec());
    }
    let (oslist, present) = oslist_text(data);
    if present {
        let toks = tokens(&Value::String(oslist));
        if has_word(&toks, _ALL_WORDS) {
            return Ok(ALL_PLATFORMS.to_vec());
        }
        let found = aliases(&toks);
        if !found.is_empty() {
            return Ok(ordered(&found));
        }
        if has_word(&toks, _DECK_WORDS) {
            return Ok(vec!["linux"]);
        }
        return Ok(fallback_platforms(data));
    }
    let fallback = fallback_platforms(data);
    Ok(if fallback.is_empty() {
        ALL_PLATFORMS.to_vec()
    } else {
        fallback
    })
}

fn depot_matches_platform(depot_data: &Value, platform: &str) -> Result<bool, String> {
    if !is_py_dict(depot_data) {
        return Ok(false);
    }
    let Some(plat) = platform_alias(platform.trim().to_lowercase().as_str()) else {
        return Ok(false);
    };
    let plats = platforms_for_depot_value(depot_data)?;
    Ok(plats == ALL_PLATFORMS.to_vec() || plats.contains(&plat))
}

fn platforms_of(depot_data: &Value) -> Result<Vec<&'static str>, String> {
    if is_py_dict(depot_data) {
        platforms_for_depot_value(depot_data)
    } else {
        Ok(Vec::new())
    }
}

fn depot_is_only(depot_data: &Value, platform: &str) -> Result<bool, String> {
    let plats = platforms_of(depot_data)?;
    Ok(plats.contains(&platform) && !plats.contains(&"windows") && !plats.contains(&"linux"))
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

fn extract_arch_code(depot_data: &Value, desc: &Value) -> Result<Option<String>, String> {
    let Value::String(desc) = desc else {
        let kind = if matches!(desc, Value::Null) {
            "None"
        } else {
            py_type_name(desc)
        };
        return Err(format!("TypeError: '{kind}' is not an instance of 'str'"));
    };
    depot_tag_helpers_rs::port::extract_arch_code(depot_data.clone(), desc.clone())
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
        if depot_is_only(d_data, "macos")? || depot_is_only(d_data, "android")? {
            continue;
        }
        let plats = platforms_for_depot_value(d_data)?;
        if plats != ALL_PLATFORMS.to_vec()
            && plats.contains(&"linux")
            && !plats.contains(&"windows")
        {
            has_linux = true;
            break;
        }
    }

    let target_lower = target_platform.to_lowercase();
    let active_platform = match target_lower.as_str() {
        "macosx" | "macos" => "macos",
        "android" => "android",
        "linux" if has_linux => "linux",
        _ => "windows",
    };

    let mut has_64 = false;
    for (_, d_data) in &dicts {
        if !depot_matches_platform(d_data, active_platform)? {
            continue;
        }
        let desc = field_or_empty(d_data, "desc")?;
        if extract_arch_code(d_data, &desc)?.as_deref() == Some("x64") {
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
        if active_platform != "macos" && depot_is_only(d_data, "macos")? {
            continue;
        }
        if active_platform != "android" && depot_is_only(d_data, "android")? {
            continue;
        }
        if platforms_of(d_data)?.is_empty() {
            continue;
        }
        if is_bonus_or_media_depot_value(d_data)?
            || !depot_matches_platform(d_data, active_platform)?
        {
            continue;
        }
        if has_64 {
            let desc = field_or_empty(d_data, "desc")?;
            if extract_arch_code(d_data, &desc)?.as_deref() == Some("x86") {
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
            if !depot_is_only(d_data, "macos")?
                && !depot_is_only(d_data, "android")?
                && depot_matches_platform(d_data, active_platform)?
            {
                selected.push(Value::String(py_str(d_id)));
            }
        }
    }

    Ok(selected)
}

/// Port of `format_size` (`src/ui/dialogs/depot_selection/rules.py:196`).
pub fn format_size(size_bytes: Value) -> Result<Value, String> {
    Ok(Value::String(executable_scanner_rs::port::format_size(
        size_bytes,
    )?))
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
    let tail = |id: &str, value: Value| {
        Value::Object(Map::from_iter([(
            "$tuple".to_string(),
            Value::Array(vec![Value::String(id.to_string()), value]),
        )]))
    };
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
            && (depot_is_only(d_data, "macos")?
                || depot_is_only(d_data, "android")?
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
