//! The Rust port of `src/deps/steamless.py`.
//!
//! Pure helpers only: `unpack` and the PE/variant classes stay in Python.
//! Numbers cross as `serde_json::Value` so Python's unbounded integers keep their
//! exact results (`$int` markers included), and errors carry the CPython messages.

#![forbid(unsafe_code)]

use serde_json::Value;

const MASK32: i128 = 0xFFFF_FFFF;
const DELTA: i128 = 2_654_435_769;

/// Python's `int` (or `$int` marker) as an unbounded number.
fn py_int(value: &Value) -> Result<i128, String> {
    match value {
        Value::Number(number) => {
            if let Some(v) = number.as_i64() {
                return Ok(i128::from(v));
            }
            if let Some(v) = number.as_u64() {
                return Ok(i128::from(v));
            }
            Err(format!("TypeError: unsupported integer value: {number}"))
        }
        Value::Bool(flag) => Ok(i128::from(*flag)),
        Value::String(text) => text
            .trim()
            .parse::<i128>()
            .map_err(|_| format!("TypeError: unsupported integer value: {text}")),
        Value::Object(map) => {
            let Some(Value::String(digits)) = map.get("$int") else {
                return Err(format!("TypeError: unsupported integer value: {value}"));
            };
            digits
                .parse::<i128>()
                .map_err(|_| format!("TypeError: unsupported integer value: {digits}"))
        }
        other => Err(format!("TypeError: unsupported integer value: {other}")),
    }
}

/// An optional Python argument: omitted falls back to the source default, `None` stays a value.
fn py_int_or(value: &Option<Value>, default: i128) -> Result<i128, String> {
    match value {
        None => Ok(default),
        Some(value) => py_int(value),
    }
}

/// Python's `int` for `pattern_find` tokens (`int(token, 16)`).
fn py_int_hex(token: &str) -> Result<i128, String> {
    let invalid = || format!("ValueError: invalid literal for int() with base 16: '{token}'");
    let mut text = token.trim();
    let mut sign: i128 = 1;
    if let Some(rest) = text.strip_prefix('-') {
        sign = -1;
        text = rest;
    } else if let Some(rest) = text.strip_prefix('+') {
        text = rest;
    }
    if let Some(rest) = text.strip_prefix("0x").or_else(|| text.strip_prefix("0X")) {
        text = rest;
    }
    if text.is_empty() {
        return Err(invalid());
    }
    // `_` is allowed only between digits, never doubled or at either end.
    let chars: Vec<char> = text.chars().collect();
    let mut value: i128 = 0;
    let mut prev_digit = false;
    for (i, c) in chars.iter().enumerate() {
        if *c == '_' {
            let next_digit = i + 1 < chars.len() && hex_digit(chars[i + 1]).is_some();
            if !(prev_digit && next_digit) {
                return Err(invalid());
            }
            prev_digit = false;
            continue;
        }
        let digit = hex_digit(*c).ok_or_else(invalid)?;
        // `int()` is unbounded; a value past i128 can never equal a byte anyway.
        value = value.saturating_mul(16).saturating_add(i128::from(digit));
        prev_digit = true;
    }
    Ok(value.saturating_mul(sign))
}

/// A digit of base 16: ASCII `0-9`, `a-f`, `A-F`, or a Unicode decimal digit.
fn hex_digit(c: char) -> Option<u8> {
    match c {
        '0'..='9' => Some(c as u8 - b'0'),
        'a'..='f' => Some(c as u8 - b'a' + 10),
        'A'..='F' => Some(c as u8 - b'A' + 10),
        _ => nd_digit(c),
    }
}

/// `unicodedata.category(c) == "Nd"` coverage: every decimal-digit block and its digit value.
fn nd_digit(c: char) -> Option<u8> {
    const BLOCKS: [(u32, u32, u8); 71] = [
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
    let code = u32::from(c);
    for (start, end, offset) in BLOCKS {
        if code >= start && code <= end {
            let value = (code - start + u32::from(offset)) % 10;
            return Some(value as u8);
        }
    }
    None
}

/// A Python integer result: a plain JSON number when it fits, `$int` when it does not.
fn int_value(value: i128) -> Value {
    match i64::try_from(value) {
        Ok(v) => Value::from(v),
        Err(_) => serde_json::json!({"$int": value.to_string()}),
    }
}

/// Port of `align_up` (`src/deps/steamless.py:41`).
pub fn align_up(value: Value, alignment: Value) -> Result<Value, String> {
    let value = py_int(&value)?;
    let alignment = py_int(&alignment)?;
    if alignment == 0 {
        return Ok(int_value(value));
    }
    let sum = value
        .checked_add(alignment)
        .and_then(|v| v.checked_sub(1))
        .ok_or_else(|| "OverflowError: integer arithmetic overflow".to_string())?;
    Ok(int_value(sum & !(alignment - 1)))
}

/// Port of `pattern_find` (`src/deps/steamless.py:45`).
///
/// `start` defaults to `0` in the source.
pub fn pattern_find(buf: Vec<u8>, pattern: String, start: Option<Value>) -> Result<Value, String> {
    let start = py_int_or(&start, 0)?;
    let tokens: Vec<&str> = pattern.split_whitespace().collect();
    let plen = tokens.len();
    let mut mask = Vec::with_capacity(plen);
    let mut bytes_pat: Vec<i128> = Vec::with_capacity(plen);
    for token in &tokens {
        let wildcard = *token == "??";
        mask.push(wildcard);
        bytes_pat.push(if wildcard { 0 } else { py_int_hex(token)? });
    }

    let end = buf.len() as i128 - plen as i128;
    let mut i = start;
    while i <= end {
        let mut ok = true;
        for j in 0..plen {
            if mask[j] {
                continue;
            }
            let index = py_index(i + j as i128, buf.len())?;
            if i128::from(buf[index]) != bytes_pat[j] {
                ok = false;
                break;
            }
        }
        if ok {
            return Ok(int_value(i));
        }
        i += 1;
    }
    Ok(Value::from(-1))
}

/// Python's list indexing for `buf[i]`: negative indices wrap, out of range throws.
fn py_index(index: i128, len: usize) -> Result<usize, String> {
    let len = len as i128;
    let resolved = if index < 0 { len + index } else { index };
    if resolved < 0 || resolved >= len {
        return Err("IndexError: index out of range".to_string());
    }
    Ok(resolved as usize)
}

/// Port of `steam_xor` (`src/deps/steamless.py:60`).
///
/// `key` defaults to `0` in the source. The caller's buffer is mutated in place by
/// the Python source; the wrapper decides whether the buffer is writable.
pub fn steam_xor(data: &mut [u8], size: Value, key: Option<Value>) -> Result<Value, String> {
    let size = py_int(&size)?;
    let mut key = py_int_or(&key, 0)?;
    let len = data.len() as i128;
    let mut offset: i128 = 0;
    if key == 0 {
        if size < 4 {
            return Ok(Value::from(0));
        }
        if len < 4 {
            return Err(struct_unpack_error(0, len));
        }
        key = i128::from(u32::from_le_bytes([data[0], data[1], data[2], data[3]]));
        offset = 4;
    }
    let mut x = offset;
    while x + 4 <= size {
        if x + 4 > len {
            return Err(struct_unpack_error(x, len));
        }
        let at = x as usize;
        let val = u32::from_le_bytes([data[at], data[at + 1], data[at + 2], data[at + 3]]);
        data[at..at + 4].copy_from_slice(&(val ^ key as u32).to_le_bytes());
        key = i128::from(val);
        x += 4;
    }
    Ok(int_value(key))
}

fn struct_unpack_error(offset: i128, len: i128) -> String {
    format!(
        "struct.error: unpack_from requires a buffer of at least {} bytes for unpacking 4 bytes at offset {offset} (actual buffer size is {len})",
        offset + 4
    )
}

/// Port of `xtea_decrypt_pass2` (`src/deps/steamless.py:74`).
///
/// `rounds` defaults to `32` in the source.
pub fn xtea_decrypt_pass2(
    keys: Vec<Value>,
    v1: Value,
    v2: Value,
    rounds: Option<Value>,
) -> Result<Value, String> {
    let mut keys = keys
        .iter()
        .map(py_int)
        .collect::<Result<Vec<i128>, String>>()?;
    for key in &mut keys {
        *key &= MASK32;
    }
    let v1_raw = py_int(&v1)?;
    let v2_raw = py_int(&v2)?;
    let rounds = py_int_or(&rounds, 32)?;
    if rounds <= 0 {
        return Ok(serde_json::json!({
            "$tuple": [int_value(v1_raw), int_value(v2_raw)]
        }));
    }
    // The source does not mask the incoming pair: the first round shifts the raw
    // value (arithmetic shift, possibly negative), so masking here would diverge.
    let mut v1 = v1_raw;
    let mut v2 = v2_raw;
    let mut s = (DELTA * rounds) & MASK32;
    let mut n: i128 = 0;
    while n < rounds {
        let t = (((v1 << 4) & MASK32) ^ (v1 >> 5)) + v1;
        let k = *keys
            .get((s >> 11 & 3) as usize)
            .ok_or_else(|| "IndexError: list index out of range".to_string())?;
        v2 = (v2 - ((t ^ ((s + k) & MASK32)) & MASK32)) & MASK32;
        s = (s - DELTA) & MASK32;
        let t = (((v2 << 4) & MASK32) ^ (v2 >> 5)) + v2;
        let k = *keys
            .get((s & 3) as usize)
            .ok_or_else(|| "IndexError: list index out of range".to_string())?;
        v1 = (v1 - ((t ^ ((s + k) & MASK32)) & MASK32)) & MASK32;
        n += 1;
    }
    Ok(serde_json::json!({"$tuple": [v1, v2]}))
}
