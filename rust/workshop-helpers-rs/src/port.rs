//! The Rust port of `src/utils/workshop_helpers.py`.
//!
//! Return `Err` where the source throws or raises: the caller gets an error there too.

#![forbid(unsafe_code)]

const DECIMAL_RANGES: &str = "48-57,1632-1641,1776-1785,1984-1993,2406-2415,2534-2543,2662-2671,2790-2799,2918-2927,3046-3055,3174-3183,3302-3311,3430-3439,3558-3567,3664-3673,3792-3801,3872-3881,4160-4169,4240-4249,6112-6121,6160-6169,6470-6479,6608-6617,6784-6793,6800-6809,6992-7001,7088-7097,7232-7241,7248-7257,42528-42537,43216-43225,43264-43273,43472-43481,43504-43513,43600-43609,44016-44025,65296-65305,66720-66729,68912-68921,68928-68937,69734-69743,69872-69881,69942-69951,70096-70105,70384-70393,70736-70745,70864-70873,71248-71257,71360-71369,71376-71395,71472-71481,71904-71913,72016-72025,72688-72697,72784-72793,73040-73049,73120-73129,73552-73561,90416-90425,92768-92777,92864-92873,93008-93017,93552-93561,118000-118009,120782-120831,123200-123209,123632-123641,124144-124153,124401-124410,125264-125273,130032-130041";

fn py_isspace(c: char) -> bool {
    c.is_whitespace() || ('\u{1c}'..='\u{1f}').contains(&c)
}

fn py_strip(text: &str) -> &str {
    text.trim_matches(py_isspace)
}

fn is_decimal_digit(c: char) -> bool {
    let cp = c as u32;
    DECIMAL_RANGES.split(',').any(|part| {
        let Some((start, end)) = part.split_once('-') else {
            return false;
        };
        let (Ok(start), Ok(end)) = (start.parse::<u32>(), end.parse::<u32>()) else {
            return false;
        };
        (start..=end).contains(&cp)
    })
}

fn is_emoji(c: char) -> bool {
    c >= '\u{10000}'
        || ('\u{2600}'..='\u{26FF}').contains(&c)
        || ('\u{2700}'..='\u{27BF}').contains(&c)
}

/// Port of `strip_emojis` (`src/utils/workshop_helpers.py:12`).
pub fn strip_emojis(text: String) -> Result<String, String> {
    if text.is_empty() {
        return Ok(String::new());
    }
    let mut clean = String::new();
    let mut pending_space = false;
    for c in text.chars() {
        if is_emoji(c) {
            continue;
        }
        if py_isspace(c) {
            if !clean.is_empty() {
                pending_space = true;
            }
        } else {
            if pending_space {
                clean.push(' ');
                pending_space = false;
            }
            clean.push(c);
        }
    }
    if clean.is_empty() || matches!(clean.as_str(), "." | "'" | "\"" | "-") {
        return Ok(py_strip(&text).to_string());
    }
    Ok(clean)
}

/// Port of `extract_workshop_id` (`src/utils/workshop_helpers.py:307`).
pub fn extract_workshop_id(raw: String) -> Result<Option<String>, String> {
    let raw = py_strip(&raw);
    for (index, c) in raw.char_indices() {
        if c != '?' && c != '&' {
            continue;
        }
        let Some(rest) = raw.get(index + 1..) else {
            continue;
        };
        if !rest.starts_with("id=") {
            continue;
        }
        let digit_start = index + 4;
        let digits: String = raw[digit_start..]
            .chars()
            .take_while(|&digit| is_decimal_digit(digit))
            .collect();
        if !digits.is_empty() {
            return Ok(Some(digits));
        }
    }
    if !raw.is_empty() && raw.chars().all(is_decimal_digit) {
        return Ok(Some(raw.to_string()));
    }
    Ok(None)
}

/// Port of `parse_workshop_ids` (`src/utils/workshop_helpers.py:318`).
pub fn parse_workshop_ids(text: String) -> Result<Vec<String>, String> {
    let mut ids: Vec<String> = Vec::new();
    let mut token = String::new();
    let flush = |token: &mut String, ids: &mut Vec<String>| -> Result<(), String> {
        let owned = std::mem::take(token);
        let t = py_strip(&owned);
        if let Some(wid) = extract_workshop_id(t.to_string())?
            && !ids.contains(&wid)
        {
            ids.push(wid);
        }
        Ok(())
    };
    for c in text.chars() {
        if c == ',' || py_isspace(c) {
            flush(&mut token, &mut ids)?;
        } else {
            token.push(c);
        }
    }
    flush(&mut token, &mut ids)?;
    Ok(ids)
}
