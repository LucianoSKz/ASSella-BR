//! The Rust port of `src/utils/depot_utils.py`.
//!
//! Return `Err` where the source throws or raises: the caller gets an error there too.

#![forbid(unsafe_code)]

use serde_json::{Map, Value};

const BLACKLISTED_DEPOTS: &[&str] = &[
    "1034630", "228980", "228981", "228982", "228983", "228984", "228985", "228986", "228987",
    "228988", "228989", "228990", "229000", "229001", "229002", "229003", "229004", "229005",
    "229006", "229007", "229010", "229011", "229012", "229020", "229030", "229031", "229032",
    "229033", "239142", "798541", "798542", "798543",
];

const REDIST_NAME_KEYWORDS: &[&str] = &[
    "directx",
    "vc redist",
    "vcredist",
    "visual c++",
    "dotnet",
    ".net framework",
    ".net core",
    "openal",
    "physx",
    "installscript",
    "prerequisites",
    "redistributable",
    "steamworks shared",
];

const MARKERS: &[&str] = &[
    "$bytes",
    "$codepoints",
    "$complex",
    "$date",
    "$datetime",
    "$decimal",
    "$dict",
    "$float",
    "$fraction",
    "$int",
    "$num",
    "$path",
    "$range",
    "$repr",
    "$set",
    "$time",
    "$timedelta",
    "$tuple",
    "$undefined",
    "$utf16",
    "$uuid",
];

// Python `str.isdigit()` code points, generated from the running interpreter.
const DIGIT_RANGES: &str = "48-57,178-179,185,1632-1641,1776-1785,1984-1993,2406-2415,2534-2543,2662-2671,2790-2799,2918-2927,3046-3055,3174-3183,3302-3311,3430-3439,3558-3567,3664-3673,3792-3801,3872-3881,4160-4169,4240-4249,4969-4977,6112-6121,6160-6169,6470-6479,6608-6618,6784-6793,6800-6809,6992-7001,7088-7097,7232-7241,7248-7257,8304,8308-8313,8320-8329,9312-9320,9332-9340,9352-9360,9450,9461-9469,9471,10102-10110,10112-10120,10122-10130,42528-42537,43216-43225,43264-43273,43472-43481,43504-43513,43600-43609,44016-44025,65296-65305,66720-66729,68160-68163,68912-68921,69216-69224,69714-69722,69734-69743,69872-69881,69942-69951,70096-70105,70384-70393,70736-70745,70864-70873,71248-71257,71360-71369,71472-71481,71904-71913,72016-72025,72784-72793,73040-73049,73120-73129,73552-73561,92768-92777,92864-92873,93008-93017,120782-120831,123200-123209,123632-123641,124144-124153,125264-125273,127232-127242,130032-130041";

const DECIMAL_BLOCKS: &[u32] = &[
    48, 1632, 1776, 1984, 2406, 2534, 2662, 2790, 2918, 3046, 3174, 3302, 3430, 3558, 3664, 3792,
    3872, 4160, 4240, 6112, 6160, 6470, 6608, 6784, 6800, 6992, 7088, 7232, 7248, 42528, 43216,
    43264, 43472, 43504, 43600, 44016, 65296, 66720, 68912, 69734, 69872, 69942, 70096, 70384,
    70736, 70864, 71248, 71360, 71472, 71904, 72016, 72784, 73040, 73120, 73552, 92768, 92864,
    93008, 120782, 120792, 120802, 120812, 120822, 123200, 123632, 124144, 125264, 130032,
];

fn py_isdigit(c: char) -> bool {
    let cp = c as u32;
    DIGIT_RANGES
        .split(',')
        .any(|part| match part.split_once('-') {
            Some((a, b)) => a
                .parse::<u32>()
                .is_ok_and(|a| b.parse::<u32>().is_ok_and(|b| (a..=b).contains(&cp))),
            None => part.parse::<u32>() == Ok(cp),
        })
}

fn decimal_value(c: char) -> Option<u32> {
    let cp = c as u32;
    DECIMAL_BLOCKS
        .iter()
        .find(|&&start| (start..start + 10).contains(&cp))
        .map(|&start| cp - start)
}

fn py_isspace(c: char) -> bool {
    c.is_whitespace() || ('\u{1c}'..='\u{1f}').contains(&c)
}

fn py_strip(text: &str) -> &str {
    text.trim_matches(py_isspace)
}

fn is_marker(map: &Map<String, Value>) -> bool {
    map.len() == 1
        && map
            .keys()
            .next()
            .is_some_and(|k| MARKERS.contains(&k.as_str()))
}

fn is_dict(value: &Value) -> bool {
    matches!(value, Value::Object(map) if !is_marker(map))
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
                if let Some(inner) = map.get("$undefined") {
                    let _ = inner;
                    return false;
                }
                if let Some(inner) = map.get("$num").and_then(Value::as_str) {
                    return inner != "-0";
                }
                if let Some(inner) = map.get("$int").and_then(Value::as_str) {
                    return inner.chars().any(|c| !matches!(c, '0' | '-' | '+'));
                }
                if let Some(inner) = map.get("$float").and_then(Value::as_str) {
                    return inner.parse::<f64>().is_ok_and(|f| f != 0.0);
                }
                for key in ["$tuple", "$set"] {
                    if let Some(Value::Array(items)) = map.get(key) {
                        return !items.is_empty();
                    }
                }
                if let Some(items) = map.get("$dict").and_then(Value::as_array) {
                    return !items.is_empty();
                }
                if let Some(inner) = map.get("$object").and_then(Value::as_object) {
                    return !inner.is_empty();
                }
                if map.contains_key("$bytes") {
                    return map["$bytes"].as_array().is_some_and(|b| !b.is_empty());
                }
                if map.contains_key("$path") {
                    return true;
                }
            }
            !map.is_empty()
        }
    }
}

fn py_repr_str(text: &str) -> String {
    let quote = if text.contains('\'') && !text.contains('"') {
        '"'
    } else {
        '\''
    };
    let mut out = String::new();
    out.push(quote);
    for c in text.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '\t' => out.push_str("\\t"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            c if c == quote => {
                out.push('\\');
                out.push(c);
            }
            c => out.push(c),
        }
    }
    out.push(quote);
    out
}

fn format_dict(map: &Map<String, Value>) -> String {
    format!(
        "{{{}}}",
        map.iter()
            .map(|(k, v)| format!("{}: {}", py_repr_str(k), py_repr(v)))
            .collect::<Vec<_>>()
            .join(", ")
    )
}

fn py_repr(value: &Value) -> String {
    match value {
        Value::String(text) => py_repr_str(text),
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
                if let Some(inner) = map.get("$num").and_then(Value::as_str) {
                    return match inner {
                        "NaN" => "nan".to_string(),
                        "Infinity" => "inf".to_string(),
                        "-Infinity" => "-inf".to_string(),
                        "-0" => "-0.0".to_string(),
                        other => other.to_string(),
                    };
                }
                if map.contains_key("$undefined") {
                    return "None".to_string();
                }
                if let Some(inner) = map.get("$path") {
                    return match inner {
                        Value::String(text) => text.clone(),
                        other => py_str(other),
                    };
                }
                if let Some(inner) = map.get("$object").and_then(Value::as_object) {
                    return format_dict(inner);
                }
                if let Some(items) = map.get("$tuple").and_then(Value::as_array) {
                    let parts: Vec<String> = items.iter().map(py_repr).collect();
                    return match parts.len() {
                        0 => "()".to_string(),
                        1 => format!("({},)", parts[0]),
                        _ => format!("({})", parts.join(", ")),
                    };
                }
                if let Some(items) = map.get("$set").and_then(Value::as_array) {
                    if items.is_empty() {
                        return "set()".to_string();
                    }
                    return format!(
                        "{{{}}}",
                        items.iter().map(py_repr).collect::<Vec<_>>().join(", ")
                    );
                }
                if let Some(pairs) = map.get("$dict").and_then(Value::as_array) {
                    let parts = pairs
                        .iter()
                        .filter_map(Value::as_array)
                        .filter(|pair| pair.len() == 2)
                        .map(|pair| format!("{}: {}", py_repr(&pair[0]), py_repr(&pair[1])))
                        .collect::<Vec<_>>();
                    return format!("{{{}}}", parts.join(", "));
                }
            }
            format_dict(map)
        }
    }
}

fn object_pairs(value: &Value) -> Map<String, Value> {
    match value {
        Value::Object(map) => {
            if map.len() == 1
                && let Some(Value::Object(inner)) = map.get("$object")
            {
                inner.clone()
            } else {
                map.clone()
            }
        }
        _ => Map::new(),
    }
}

fn dict_get(value: &Value, key: &str) -> Option<Value> {
    if !is_dict(value) {
        return None;
    }
    object_pairs(value).get(key).cloned()
}

fn contains_key(value: &Value, key: &str) -> bool {
    is_dict(value) && object_pairs(value).contains_key(key)
}

fn entries(value: &Value) -> Vec<(Value, Value)> {
    match value {
        Value::Object(map) => {
            if map.len() == 1
                && let Some(Value::Object(inner)) = map.get("$object")
            {
                return inner
                    .iter()
                    .map(|(k, v)| (Value::String(k.clone()), v.clone()))
                    .collect();
            }
            if map.len() == 1
                && let Some(Value::Array(pairs)) = map.get("$dict")
            {
                return pairs
                    .iter()
                    .filter_map(|pair| {
                        let items = pair.as_array()?;
                        Some((items.first()?.clone(), items.get(1)?.clone()))
                    })
                    .collect();
            }
            map.iter()
                .map(|(k, v)| (Value::String(k.clone()), v.clone()))
                .collect()
        }
        _ => Vec::new(),
    }
}

// Python `int(text)` for a stripped string: optional sign, decimal digits, single underscores.
fn parse_int(text: &str) -> Option<i128> {
    let mut chars = text.chars().peekable();
    let negative = chars.next_if(|&c| c == '-' || c == '+') == Some('-');
    let (mut digits, mut prev, mut any) = (String::new(), false, false);
    for c in chars {
        if c == '_' {
            if !prev {
                return None;
            }
            prev = false;
            continue;
        }
        let d = decimal_value(c)?;
        digits.push((b'0' + d as u8) as char);
        prev = true;
        any = true;
    }
    if !any || !prev {
        return None;
    }
    let value = digits.parse::<i128>().ok()?;
    Some(if negative { -value } else { value })
}

fn int_of(value: &Value) -> Option<i128> {
    let text = py_str(value);
    parse_int(py_strip(&text))
}

fn push_gid(gids: &mut Vec<String>, value: &Value) {
    let text = py_str(value);
    let gid = py_strip(&text);
    if !gid.is_empty() && gid.chars().all(py_isdigit) {
        gids.push(gid.to_string());
    }
}

/// Port of `extract_depot_ids` (`src/utils/depot_utils.py:47`).
pub fn extract_depot_ids(depots_obj: Value) -> Result<Value, String> {
    if !py_truthy(&depots_obj) {
        return Ok(serde_json::json!({"$set": []}));
    }
    let items: Vec<Value> = match &depots_obj {
        Value::Object(map) if !is_marker(map) || map.len() == 1 && map.contains_key("$dict") => {
            entries(&depots_obj).into_iter().map(|(k, _)| k).collect()
        }
        Value::Object(map) => {
            let mut found = None;
            for key in ["$set", "$tuple"] {
                if let Some(Value::Array(items)) = map.get(key) {
                    found = Some(items.clone());
                }
            }
            match found {
                Some(items) => items,
                None => return Ok(serde_json::json!({"$set": []})),
            }
        }
        Value::Array(items) => items.clone(),
        _ => return Ok(serde_json::json!({"$set": []})),
    };
    let mut out: Vec<String> = Vec::new();
    for item in items {
        let text = py_str(&item);
        let stripped = py_strip(&text).to_string();
        if !stripped.is_empty() && !out.contains(&stripped) {
            out.push(stripped);
        }
    }
    Ok(serde_json::json!({"$set": out}))
}

/// Port of `is_redist_or_dependency` (`src/utils/depot_utils.py:58`).
pub fn is_redist_or_dependency(dinfo: Value, did_str: String) -> Result<bool, String> {
    if BLACKLISTED_DEPOTS.contains(&did_str.as_str()) {
        return Ok(true);
    }
    if !is_dict(&dinfo) {
        return Ok(false);
    }
    let shared = dict_get(&dinfo, "sharedinstall").unwrap_or(Value::Null);
    let shared = py_str(&shared).trim().to_lowercase();
    if matches!(shared.as_str(), "1" | "true" | "yes") {
        return Ok(true);
    }
    let system = dict_get(&dinfo, "system").unwrap_or(Value::Null);
    let is_one = match &system {
        Value::Bool(true) => true,
        Value::Number(n) => n.as_f64() == Some(1.0),
        Value::String(s) => s == "1",
        _ => false,
    };
    if is_one {
        return Ok(true);
    }
    let from_app = dict_get(&dinfo, "depotfromapp").unwrap_or(Value::Null);
    let from_app = if py_truthy(&from_app) {
        py_strip(&py_str(&from_app)).to_string()
    } else {
        String::new()
    };
    if !from_app.is_empty()
        && (BLACKLISTED_DEPOTS.contains(&from_app.as_str())
            || from_app == "228980"
            || from_app == "1034630")
    {
        return Ok(true);
    }
    let name = dict_get(&dinfo, "name").unwrap_or(Value::Null);
    if py_truthy(&name) {
        let Value::String(text) = name else {
            return Err(format!(
                "AttributeError: '{}' object has no attribute 'lower'",
                type_name(&name)
            ));
        };
        let lower = text.to_lowercase();
        if REDIST_NAME_KEYWORDS.iter().any(|kw| lower.contains(kw)) {
            return Ok(true);
        }
    }
    Ok(false)
}

fn type_name(value: &Value) -> &'static str {
    match value {
        Value::Null => "NoneType",
        Value::Bool(_) => "bool",
        Value::Number(n) if n.is_i64() || n.is_u64() => "int",
        Value::Number(_) => "float",
        Value::String(_) => "str",
        Value::Array(_) => "list",
        Value::Object(map) => {
            if map.len() == 1 && map.contains_key("$tuple") {
                "tuple"
            } else if map.len() == 1 && map.contains_key("$set") {
                "set"
            } else if map.len() == 1 && (map.contains_key("$object") || map.contains_key("$dict")) {
                "dict"
            } else if map.len() == 1 && map.contains_key("$int") {
                "int"
            } else if map.len() == 1 && map.contains_key("$float") {
                "float"
            } else if map.len() == 1 && map.contains_key("$bytes") {
                "bytes"
            } else {
                "dict"
            }
        }
    }
}

fn manifest_entry(value: &Value, branch: &str) -> Option<Value> {
    let manifests = dict_get(value, "manifests")?;
    if !is_dict(&manifests) {
        return None;
    }
    let branch_entry = dict_get(&manifests, branch).filter(py_truthy);
    branch_entry.or_else(|| dict_get(&manifests, "public").filter(py_truthy))
}

/// Port of `is_zero_byte_depot` (`src/utils/depot_utils.py:76`).
pub fn is_zero_byte_depot(dinfo: Value, branch: String) -> Result<bool, String> {
    if !is_dict(&dinfo) {
        return Ok(false);
    }
    let mut size = dict_get(&dinfo, "size");
    let mut download = dict_get(&dinfo, "download");
    let manifests = dict_get(&dinfo, "manifests");
    if let Some(entry) = manifest_entry(&dinfo, &branch)
        && is_dict(&entry)
    {
        if contains_key(&entry, "size")
            && let Some(v) = dict_get(&entry, "size")
            && !v.is_null()
        {
            size = Some(v);
        }
        if contains_key(&entry, "download")
            && let Some(v) = dict_get(&entry, "download")
            && !v.is_null()
        {
            download = Some(v);
        }
    }
    for value in [size.clone(), download.clone()] {
        if let Some(v) = value
            && !v.is_null()
            && let Some(n) = int_of(&v)
        {
            if n == 0 {
                return Ok(true);
            }
            if n > 0 {
                return Ok(false);
            }
        }
    }
    let no_manifests = manifests.as_ref().is_none_or(|m| !py_truthy(m));
    let size_missing = size.as_ref().is_none_or(Value::is_null);
    let download_missing = download.as_ref().is_none_or(Value::is_null);
    Ok(no_manifests && size_missing && download_missing)
}

/// Port of `extract_depot_size` (`src/utils/depot_utils.py:105`).
pub fn extract_depot_size(dinfo: Value, branch: String) -> Result<Option<i64>, String> {
    if !is_dict(&dinfo) {
        return Ok(None);
    }
    for key in ["size", "maxsize"] {
        if let Some(v) = dict_get(&dinfo, key)
            && !v.is_null()
            && let Some(n) = int_of(&v)
            && n > 0
        {
            return Ok(Some(n as i64));
        }
    }
    if let Some(entry) = manifest_entry(&dinfo, &branch)
        && is_dict(&entry)
    {
        for key in ["size", "download"] {
            if let Some(v) = dict_get(&entry, key)
                && !v.is_null()
                && let Some(n) = int_of(&v)
                && n > 0
            {
                return Ok(Some(n as i64));
            }
        }
    }
    let Some(manifests) = dict_get(&dinfo, "manifests") else {
        return Ok(None);
    };
    if is_dict(&manifests) {
        for (_, m_val) in entries(&manifests) {
            if is_dict(&m_val) {
                for key in ["size", "download"] {
                    if let Some(v) = dict_get(&m_val, key)
                        && !v.is_null()
                        && let Some(n) = int_of(&v)
                        && n > 0
                    {
                        return Ok(Some(n as i64));
                    }
                }
            }
        }
    }
    Ok(None)
}

/// Port of `is_os_filtered` (`src/utils/depot_utils.py:145`).
pub fn is_os_filtered(dinfo: Value, hide_macos: bool, hide_android: bool) -> Result<bool, String> {
    if !is_dict(&dinfo) {
        return Ok(false);
    }
    let os_val = dict_get(&dinfo, "oslist").unwrap_or(Value::Null);
    let os_val = if py_truthy(&os_val) {
        py_str(&os_val).trim().to_lowercase()
    } else {
        String::new()
    };
    if os_val.is_empty() {
        return Ok(false);
    }
    if hide_macos && (os_val == "macos" || os_val == "macosx") {
        return Ok(true);
    }
    if hide_android && os_val == "android" {
        return Ok(true);
    }
    Ok(false)
}

/// Port of `_is_not_in_branch` (`src/utils/depot_utils.py:172`).
pub fn _is_not_in_branch(d_info: Value, branch: String) -> Result<bool, String> {
    if branch == "public" || !is_dict(&d_info) {
        return Ok(false);
    }
    let Some(manifests) = dict_get(&d_info, "manifests") else {
        return Ok(false);
    };
    if !is_dict(&manifests) || !py_truthy(&manifests) {
        return Ok(false);
    }
    if dict_get(&d_info, "from_dlc_app").is_some_and(|v| py_truthy(&v)) {
        return Ok(false);
    }
    Ok(!object_pairs(&manifests).contains_key(&branch))
}

/// Port of `iter_depot_manifest_gids` (`src/utils/depot_utils.py:185`).
pub fn iter_depot_manifest_gids(depot_data: Value, branch: String) -> Result<Vec<String>, String> {
    if !is_dict(&depot_data) {
        return Ok(Vec::new());
    }
    let mut gids: Vec<String> = Vec::new();
    if let Some(flat) = dict_get(&depot_data, "manifest_id")
        && !flat.is_null()
    {
        let text = py_str(&flat);
        let gid = py_strip(&text);
        if !gid.is_empty() && gid.chars().all(py_isdigit) {
            gids.push(gid.to_string());
        }
    }
    if let Some(manifests) = dict_get(&depot_data, "manifests")
        && is_dict(&manifests)
    {
        let preferred = dict_get(&manifests, &branch);
        let entries: Vec<Value> = match preferred {
            Some(value) if !value.is_null() => vec![value],
            _ => entries(&manifests).into_iter().map(|(_, v)| v).collect(),
        };
        for entry in entries {
            let value = if is_dict(&entry) {
                let gid = dict_get(&entry, "gid");
                match gid {
                    Some(v) if py_truthy(&v) => Some(v),
                    _ => dict_get(&entry, "manifest_id"),
                }
            } else {
                Some(entry)
            };
            if let Some(value) = value
                && !value.is_null()
            {
                let text = py_str(&value);
                let gid = py_strip(&text);
                if !gid.is_empty() && gid.chars().all(py_isdigit) {
                    gids.push(gid.to_string());
                }
            }
        }
    }
    Ok(gids)
}
