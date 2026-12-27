//! The Rust port of `src/utils/steam_acf.py` (pure ACF/VDF helpers).
//!
//! Return `Err` where the source throws or raises: the caller gets an error there too.

#![forbid(unsafe_code)]

use regex::Regex;
use serde_json::{Map, Value};
use std::sync::OnceLock;

const DECIMAL_RANGES: &str = "48-57,1632-1641,1776-1785,1984-1993,2406-2415,2534-2543,2662-2671,2790-2799,2918-2927,3046-3055,3174-3183,3302-3311,3430-3439,3558-3567,3664-3673,3792-3801,3872-3881,4160-4169,4240-4249,6112-6121,6160-6169,6470-6479,6608-6617,6784-6793,6800-6809,6992-7001,7088-7097,7232-7241,7248-7257,42528-42537,43216-43225,43264-43273,43472-43481,43504-43513,43600-43609,44016-44025,65296-65305,66720-66729,68912-68921,68928-68937,69734-69743,69872-69881,69942-69951,70096-70105,70384-70393,70736-70745,70864-70873,71248-71257,71360-71369,71376-71395,71472-71481,71904-71913,72016-72025,72688-72697,72784-72793,73040-73049,73120-73129,73552-73561,90416-90425,92768-92777,92864-92873,93008-93017,93552-93561,118000-118009,120782-120831,123200-123209,123632-123641,124144-124153,124401-124410,125264-125273,130032-130041";
const WS: &str = r"\s\x1c-\x1f";
const LIMB_BASE: u64 = 1_000_000_000;

fn re(pattern: &str) -> Regex {
    // INFALLIBLE: fixed pattern with no user input.
    Regex::new(pattern).expect("fixed regex")
}

fn state_flags_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| re(r#""StateFlags"[\s\x1c-\x1f]*"(\d+)""#))
}

fn size_on_disk_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| re(r#""SizeOnDisk"[\s\x1c-\x1f]*"(\d+)""#))
}

fn update_result_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| re(r#""UpdateResult"[\s\x1c-\x1f]*"(\d+)""#))
}

fn update_result_any_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| re(r#""UpdateResult"[\s\x1c-\x1f]*"\d+""#))
}

fn app_state_open_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| re(r#"("AppState"[\s\x1c-\x1f]*\{)"#))
}

fn depot_entry_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| re(r#"(?s)([ \t]*)"(\d+)"[ \t]*\r?\n[ \t]*\{(.*?)\r?\n[ \t]*\}"#))
}

fn decimal_digit(c: char) -> Option<u8> {
    let cp = c as u32;
    for part in DECIMAL_RANGES.split(',') {
        if let Some((a, b)) = part.split_once('-') {
            let (Ok(a), Ok(b)) = (a.parse::<u32>(), b.parse::<u32>()) else {
                return None;
            };
            if (a..=b).contains(&cp) {
                return Some((cp - a) as u8);
            }
        }
    }
    None
}

fn digits_mod(digits: &str, modulus: u32) -> u32 {
    digits.chars().fold(0u32, |acc, c| {
        let d = u32::from(decimal_digit(c).unwrap_or(0));
        (acc * 10 + d) % modulus
    })
}

fn parse_limbs(digits: &str) -> Vec<u64> {
    let mut limbs: Vec<u64> = vec![0];
    for c in digits.chars() {
        let mut carry = u64::from(decimal_digit(c).unwrap_or(0));
        for limb in limbs.iter_mut() {
            let v = *limb * 10 + carry;
            *limb = v % LIMB_BASE;
            carry = v / LIMB_BASE;
        }
        if carry > 0 {
            limbs.push(carry);
        }
    }
    limbs
}

fn sub_small(limbs: &mut [u64], amount: u64) {
    let mut amt = amount;
    for limb in limbs.iter_mut() {
        if amt == 0 {
            break;
        }
        if *limb >= amt {
            *limb -= amt;
            amt = 0;
        } else {
            *limb = *limb + LIMB_BASE - amt;
            amt = 1;
        }
    }
}

fn add_small(limbs: &mut Vec<u64>, amount: u64) {
    let mut carry = amount;
    for limb in limbs.iter_mut() {
        if carry == 0 {
            break;
        }
        let v = *limb + carry;
        *limb = v % LIMB_BASE;
        carry = v / LIMB_BASE;
    }
    if carry > 0 {
        limbs.push(carry);
    }
}

fn limbs_decimal(limbs: &[u64]) -> String {
    let mut iter = limbs.iter().rev();
    let mut out = iter.next().copied().unwrap_or(0).to_string();
    for limb in iter {
        out.push_str(&format!("{limb:09}"));
    }
    out
}

fn clean_flags(original: &[u64], low: u32) -> String {
    let mut limbs = original.to_vec();
    if low & 2 != 0 {
        sub_small(&mut limbs, 2);
    }
    if low & 512 != 0 {
        sub_small(&mut limbs, 512);
    }
    if low & 4 == 0 {
        add_small(&mut limbs, 4);
    }
    while limbs.len() > 1 && limbs.last() == Some(&0) {
        limbs.pop();
    }
    limbs_decimal(&limbs)
}

fn tuple_value(items: Vec<Value>) -> Value {
    Value::Object(Map::from_iter([(
        "$tuple".to_string(),
        Value::Array(items),
    )]))
}

struct VdfBlock {
    body_start: usize,
    body_end: usize,
    body: String,
}

fn find_vdf_block(content: &str, key: &str) -> Result<Option<VdfBlock>, String> {
    let pattern = format!("\"{}\"[{}]*\\{{", regex::escape(key), WS);
    let matcher = Regex::new(&pattern).map_err(|error| error.to_string())?;
    let Some(found) = matcher.find(content) else {
        return Ok(None);
    };
    let chars: Vec<char> = content.chars().collect();
    let start = content[..found.start()].chars().count();
    let Some(open_idx) = (start..chars.len()).find(|&idx| chars[idx] == '{') else {
        return Ok(None);
    };
    let mut depth: i64 = 0;
    for (idx, &ch) in chars.iter().enumerate().skip(open_idx) {
        match ch {
            '{' => depth += 1,
            '}' => {
                depth -= 1;
                if depth == 0 {
                    return Ok(Some(VdfBlock {
                        body_start: open_idx + 1,
                        body_end: idx,
                        body: chars[open_idx + 1..idx].iter().collect(),
                    }));
                }
            }
            _ => {}
        }
    }
    Ok(None)
}

fn parse_depots(body: &str) -> (Vec<String>, Map<String, Value>) {
    let mut order: Vec<String> = Vec::new();
    let mut entries: Map<String, Value> = Map::new();
    for caps in depot_entry_re().captures_iter(body) {
        let did = caps.get(2).map_or("", |m| m.as_str()).to_string();
        if !entries.contains_key(&did) {
            let text = caps.get(0).map_or("", |m| m.as_str()).to_string();
            entries.insert(did.clone(), Value::String(text));
            order.push(did);
        }
    }
    (order, entries)
}

fn py_str(value: &Value) -> String {
    match value {
        Value::Null => "None".to_string(),
        Value::Bool(flag) => (if *flag { "True" } else { "False" }).to_string(),
        Value::Number(number) => number.to_string(),
        Value::String(text) => text.clone(),
        Value::Array(items) => format!(
            "[{}]",
            items.iter().map(py_str).collect::<Vec<_>>().join(", ")
        ),
        Value::Object(map) => {
            if map.len() == 1 {
                if let Some(inner) = map.get("$int").and_then(Value::as_str) {
                    return inner.to_string();
                }
                if let Some(inner) = map.get("$float").and_then(Value::as_str) {
                    return inner.to_string();
                }
                if map.contains_key("$undefined") {
                    return "None".to_string();
                }
                if let Some(items) = map.get("$tuple").and_then(Value::as_array) {
                    let parts: Vec<String> = items.iter().map(py_str).collect();
                    return match parts.len() {
                        0 => "()".to_string(),
                        1 => format!("({},)", parts[0]),
                        _ => format!("({})", parts.join(", ")),
                    };
                }
            }
            format!(
                "{{{}}}",
                map.iter()
                    .map(|(k, v)| format!("'{k}': {}", py_str(v)))
                    .collect::<Vec<_>>()
                    .join(", ")
            )
        }
    }
}

fn format_depot_entry(indent: &str, depot_id: &str, size: &Value) -> String {
    let size = py_str(size);
    format!(
        "{indent}\"{depot_id}\"\n{indent}{{\n{indent}\t\"manifest\"\t\t\"0\"\n{indent}\t\"size\"\t\t\"{size}\"\n{indent}}}"
    )
}

/// Port of `_find_vdf_block` (`src/utils/steam_acf.py:111`).
pub fn _find_vdf_block(content: String, key: String) -> Result<Option<serde_json::Value>, String> {
    Ok(find_vdf_block(&content, &key)?.map(|block| {
        tuple_value(vec![
            Value::from(block.body_start as u64),
            Value::from(block.body_end as u64),
            Value::String(block.body),
        ])
    }))
}

/// Port of `_detect_broken_acf` (`src/utils/steam_acf.py:129`).
pub fn _detect_broken_acf(content: String) -> Result<bool, String> {
    let flags = state_flags_re().captures(&content).map_or(0, |caps| {
        digits_mod(caps.get(1).map_or("", |m| m.as_str()), 8)
    });
    let zero_size = match size_on_disk_re().captures(&content) {
        None => true,
        Some(caps) => caps
            .get(1)
            .map_or("", |m| m.as_str())
            .chars()
            .all(|ch| decimal_digit(ch) == Some(0)),
    };
    let empty_depots = match find_vdf_block(&content, "InstalledDepots")? {
        None => true,
        Some(block) => parse_depots(&block.body).0.is_empty(),
    };
    Ok(flags & 4 != 0 && (empty_depots || zero_size))
}

/// Port of `_normalize_state_flags` (`src/utils/steam_acf.py:156`).
pub fn _normalize_state_flags(content: String) -> Result<serde_json::Value, String> {
    let Some(flags_caps) = state_flags_re().captures(&content) else {
        return Ok(tuple_value(vec![
            Value::String(content),
            Value::Bool(false),
        ]));
    };
    let flags_digits = flags_caps.get(1).map_or("", |m| m.as_str());
    let low = digits_mod(flags_digits, 1024);
    if low & 514 == 0 {
        return Ok(tuple_value(vec![
            Value::String(content),
            Value::Bool(false),
        ]));
    }
    let original = parse_limbs(flags_digits);
    let clean = clean_flags(&original, low);
    let mut new_content = content.clone();
    if limbs_decimal(&original) != clean {
        new_content = state_flags_re()
            .replace_all(&new_content, format!("\"StateFlags\"\t\t\"{clean}\""))
            .into_owned();
    }
    if let Some(caps) = update_result_re().captures(&content)
        && caps.get(1).map_or("", |m| m.as_str()) != "0"
    {
        new_content = update_result_any_re()
            .replace_all(&new_content, "\"UpdateResult\"\t\t\"0\"")
            .into_owned();
    }
    let changed = new_content != content;
    Ok(tuple_value(vec![
        Value::String(new_content),
        Value::Bool(changed),
    ]))
}

/// Port of `_parse_installed_depots` (`src/utils/steam_acf.py:296`).
pub fn _parse_installed_depots(body: String) -> Result<serde_json::Value, String> {
    let (order, entries) = parse_depots(&body);
    let ids = order.into_iter().map(Value::String).collect();
    Ok(tuple_value(vec![Value::Array(ids), Value::Object(entries)]))
}

/// Port of `_format_depot_entry` (`src/utils/steam_acf.py:308`).
pub fn _format_depot_entry(
    indent: String,
    depot_id: String,
    size: serde_json::Value,
) -> Result<String, String> {
    Ok(format_depot_entry(&indent, &depot_id, &size))
}

/// Port of `_merge_installed_depots` (`src/utils/steam_acf.py:324`).
pub fn _merge_installed_depots(
    content: String,
    wanted: Vec<String>,
    per_depot_size: serde_json::Value,
) -> Result<serde_json::Value, String> {
    let Some(block) = find_vdf_block(&content, "InstalledDepots")? else {
        return Ok(tuple_value(vec![
            Value::String(content),
            Value::Array(Vec::new()),
        ]));
    };
    let (order, entries) = parse_depots(&block.body);
    let missing: Vec<String> = wanted
        .iter()
        .filter(|depot| !entries.contains_key(depot.as_str()))
        .cloned()
        .collect();
    if missing.is_empty() {
        return Ok(tuple_value(vec![
            Value::String(content),
            Value::Array(Vec::new()),
        ]));
    }
    let indent = depot_entry_re().captures(&block.body).map_or_else(
        || "\t\t".to_string(),
        |caps| caps.get(1).map_or("", |m| m.as_str()).to_string(),
    );
    let mut entry_texts: Vec<String> = order
        .iter()
        .filter_map(|did| entries.get(did))
        .filter_map(|value| value.as_str())
        .map(str::to_string)
        .collect();
    entry_texts.extend(
        missing
            .iter()
            .map(|did| format_depot_entry(&indent, did, &per_depot_size)),
    );
    let new_body = format!("\n{}\n", entry_texts.join("\n"));
    let chars: Vec<char> = content.chars().collect();
    let mut new_content: String = chars[..block.body_start].iter().collect();
    new_content.push_str(&new_body);
    new_content.extend(&chars[block.body_end..]);
    Ok(tuple_value(vec![
        Value::String(new_content),
        Value::Array(missing.into_iter().map(Value::String).collect()),
    ]))
}

/// Port of `_insert_installed_depots_block` (`src/utils/steam_acf.py:352`).
pub fn _insert_installed_depots_block(
    content: String,
    wanted: Vec<String>,
    per_depot_size: serde_json::Value,
) -> Result<serde_json::Value, String> {
    if wanted.is_empty() {
        return Ok(tuple_value(vec![
            Value::String(content),
            Value::Array(Vec::new()),
        ]));
    }
    let entries: Vec<String> = wanted
        .iter()
        .map(|depot| format_depot_entry("\t\t", depot, &per_depot_size))
        .collect();
    let new_block = format!("\t\"InstalledDepots\"\n\t{{\n{}\n\t}}", entries.join("\n"));
    let Some(found) = app_state_open_re().find(&content) else {
        return Ok(tuple_value(vec![
            Value::String(content),
            Value::Array(Vec::new()),
        ]));
    };
    let end = content[..found.end()].chars().count();
    let chars: Vec<char> = content.chars().collect();
    let mut new_content: String = chars[..end].iter().collect();
    new_content.push('\n');
    new_content.push_str(&new_block);
    new_content.extend(&chars[end..]);
    Ok(tuple_value(vec![
        Value::String(new_content),
        Value::Array(wanted.into_iter().map(Value::String).collect()),
    ]))
}
