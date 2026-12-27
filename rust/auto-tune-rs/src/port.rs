//! The Rust port of `src/utils/auto_tune.py`.
//!
//! Return `Err` where the source throws or raises: the caller gets an error there too.

#![forbid(unsafe_code)]

use num_bigint::BigInt;
use num_traits::{FromPrimitive, Signed, ToPrimitive, Zero};
use serde_json::{Map, Value, json};
use std::cmp::Ordering;
use std::str::FromStr;

const MIN_CONCURRENCY: i64 = 2;
const MAX_CONCURRENCY: i64 = 30;
const STEP: i64 = 2;
const DEFAULT_START: i64 = 8;
const SPEED_EPS_BPS: f64 = 1024.0;
const MIB_F64: f64 = 1024.0 * 1024.0;
const MIN_WIRE_BYTES_FOR_LEARNING: f64 = 33_554_432.0;
const MIN_SECONDS_FOR_LEARNING: f64 = 8.0;
const EWMA_ALPHA: f64 = 0.4;
const REPROBE_EVERY: i64 = 6;
const CLEARLY_BETTER: f64 = 1.04;

const MARKER_KEYS: &str = " $bytes $codepoints $complex $cycle $date $datetime $decimal $dict $float $fraction $int $num $numpy $object $path $range $repr $set $time $timedelta $tuple $undefined $utf16 $uuid ";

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

#[derive(Clone, Debug)]
enum Obj {
    None,
    Bool(bool),
    Int(BigInt),
    Float(f64),
    Str(String),
    Bytes(Vec<u8>),
    List(Vec<Obj>),
    Tuple(Vec<Obj>),
    Set(Vec<Obj>),
    Dict(Vec<(Obj, Obj)>),
    Other(String, Value),
}

fn si(text: &str) -> Obj {
    Obj::Str(text.to_string())
}

fn ii(value: i64) -> Obj {
    Obj::Int(value.into())
}

fn ff(value: f64) -> Obj {
    Obj::Float(value)
}

fn is_marker_key(key: &str) -> bool {
    MARKER_KEYS.split_whitespace().any(|marker| marker == key)
}

static MARKER_TYPES: &str = "$int=int $num=float $float=float $bytes=bytes $tuple=tuple $set=set $dict=dict $object=object $path=PosixPath $decimal=Decimal $fraction=Fraction $complex=complex $date=date $datetime=datetime $time=time $timedelta=timedelta $uuid=UUID $utf16=str $codepoints=str $cycle=list $range=range";

fn marker_type(key: &str) -> &'static str {
    MARKER_TYPES
        .split_whitespace()
        .find_map(|part| {
            let (k, v) = part.split_once('=')?;
            (k == key).then_some(v)
        })
        .unwrap_or("object")
}

fn marker_shaped(keys: &[String]) -> bool {
    if keys.len() == 1 {
        return is_marker_key(&keys[0]);
    }
    let has = |name: &str| keys.iter().any(|key| key == name);
    keys.len() == 2 && ((has("$object") && has("attrs")) || (has("$repr") && has("text")))
}

fn from_val(value: &Value) -> Obj {
    match value {
        Value::Null => Obj::None,
        Value::Bool(flag) => Obj::Bool(*flag),
        Value::Number(number) => {
            number.as_i64().map(|v| Obj::Int(v.into())).or_else(|| number.as_u64().map(|v| Obj::Int(v.into()))).unwrap_or_else(|| Obj::Float(number.as_f64().unwrap_or(f64::NAN)))
        }
        Value::String(text) => Obj::Str(text.clone()),
        Value::Array(items) => Obj::List(items.iter().map(from_val).collect()),
        Value::Object(map) => from_map(map),
    }
}

fn from_map(map: &Map<String, Value>) -> Obj {
    if map.len() == 1
        && let Some((key, inner)) = map.iter().next()
    {
        let parsed = match key.as_str() {
            "$int" => inner.as_str().and_then(|s| BigInt::from_str(s).ok()).map(Obj::Int),
            "$num" => match inner.as_str() {
                Some("NaN") => Some(ff(f64::NAN)),
                Some("Infinity") => Some(ff(f64::INFINITY)),
                Some("-Infinity") => Some(ff(f64::NEG_INFINITY)),
                Some("-0") => Some(ff(-0.0)),
                Some(s) => s.parse::<f64>().ok().map(ff),
                None => None,
            },
            "$float" => inner.as_str().and_then(|s| s.parse::<f64>().ok()).map(ff),
            "$dict" => inner.as_array().map(|pairs| {
                Obj::Dict(
                    pairs
                        .iter()
                        .filter_map(|pair| {
                            let p = pair.as_array()?;
                            (p.len() >= 2).then(|| (from_val(&p[0]), from_val(&p[1])))
                        })
                        .collect(),
                )
            }),
            "$object" => {
                if let Value::Object(im) = inner {
                    Some(Obj::Dict(im.iter().map(|(k, v)| (si(k), from_val(v))).collect()))
                } else {
                    None
                }
            }
            "$tuple" => inner.as_array().map(|a| Obj::Tuple(a.iter().map(from_val).collect())),
            "$set" => inner.as_array().map(|a| Obj::Set(a.iter().map(from_val).collect())),
            "$bytes" => inner.as_array().map(|a| Obj::Bytes(a.iter().filter_map(|x| x.as_u64().map(|b| b as u8)).collect())),
            _ => None,
        };
        if let Some(obj) = parsed {
            return obj;
        }
        if is_marker_key(key) {
            return Obj::Other(marker_type(key).to_string(), Value::Object(map.clone()));
        }
    }
    if map.len() == 2
        && let (Some(Value::String(name)), Some(attrs)) = (map.get("$object"), map.get("attrs"))
        && attrs.is_object()
    {
        return Obj::Other(name.clone(), Value::Object(map.clone()));
    }
    if map.len() == 2 && map.contains_key("$repr") && map.contains_key("text") {
        return Obj::Other("object".to_string(), Value::Object(map.clone()));
    }
    Obj::Dict(map.iter().map(|(k, v)| (si(k), from_val(v))).collect())
}

fn to_val(obj: &Obj) -> Value {
    match obj {
        Obj::None => Value::Null,
        Obj::Bool(flag) => json!(flag),
        Obj::Int(value) => int_val(value),
        Obj::Float(value) => float_val(*value),
        Obj::Str(text) => Value::String(text.clone()),
        Obj::Bytes(bytes) => json!({"$bytes": bytes}),
        Obj::List(items) => Value::Array(items.iter().map(to_val).collect()),
        Obj::Tuple(items) => {
            json!({"$tuple": items.iter().map(to_val).collect::<Vec<_>>()})
        }
        Obj::Set(items) => json!({"$set": items.iter().map(to_val).collect::<Vec<_>>()}),
        Obj::Dict(entries) => {
            if entries.iter().all(|(key, _)| matches!(key, Obj::Str(_))) {
                let mut keys = Vec::new();
                let mut map = Map::new();
                for (key, value) in entries {
                    if let Obj::Str(text) = key {
                        keys.push(text.clone());
                        map.insert(text.clone(), to_val(value));
                    }
                }
                if marker_shaped(&keys) { json!({"$object": Value::Object(map)}) } else { Value::Object(map) }
            } else {
                let pairs: Vec<Value> = entries.iter().map(|(key, value)| json!([to_val(key), to_val(value)])).collect();
                json!({"$dict": pairs})
            }
        }
        Obj::Other(_, value) => value.clone(),
    }
}

fn int_val(value: &BigInt) -> Value {
    if let Some(n) = value.to_i64() {
        json!(n)
    } else if let Some(n) = value.to_u64() {
        json!(n)
    } else {
        json!({"$int": value.to_string()})
    }
}

fn float_val(value: f64) -> Value {
    if value.is_nan() {
        json!({"$num": "NaN"})
    } else if value.is_infinite() {
        json!({"$num": if value > 0.0 { "Infinity" } else { "-Infinity" }})
    } else if value == 0.0 && value.is_sign_negative() {
        json!({"$num": "-0"})
    } else {
        json!(value)
    }
}

macro_rules! match_obj {
    ($obj:expr, { $($pat:pat => $body:expr),* $(,)? }) => {
        match $obj { $($pat => $body,)* }
    };
}

fn type_name(obj: &Obj) -> &str {
    match_obj!(obj, { Obj::None => "NoneType", Obj::Bool(_) => "bool", Obj::Int(_) => "int", Obj::Float(_) => "float", Obj::Str(_) => "str", Obj::Bytes(_) => "bytes", Obj::List(_) => "list", Obj::Tuple(_) => "tuple", Obj::Set(_) => "set", Obj::Dict(_) => "dict", Obj::Other(name, _) => name })
}

fn truthy(obj: &Obj) -> bool {
    match_obj!(obj, { Obj::None => false, Obj::Bool(flag) => *flag, Obj::Int(value) => !value.is_zero(), Obj::Float(value) => !value.is_nan() && *value != 0.0, Obj::Str(text) => !text.is_empty(), Obj::Bytes(bytes) => !bytes.is_empty(), Obj::List(items) | Obj::Tuple(items) | Obj::Set(items) => !items.is_empty(), Obj::Dict(entries) => !entries.is_empty(), Obj::Other(..) => true })
}

fn repr_str(text: &str) -> String {
    let body = text.replace('\\', "\\\\").replace('\'', "\\'").replace('\n', "\\n").replace('\r', "\\r").replace('\t', "\\t");
    format!("'{body}'")
}

fn repr_bytes(bytes: &[u8]) -> String {
    let body = String::from_utf8_lossy(bytes).replace('\\', "\\\\").replace('\'', "\\'");
    format!("b'{body}'")
}

fn obj_repr(obj: &Obj) -> String {
    match_obj!(obj, { Obj::None => "None".to_string(), Obj::Bool(true) => "True".to_string(), Obj::Bool(false) => "False".to_string(), Obj::Int(value) => value.to_string(), Obj::Float(value) => format!("{value:?}").to_lowercase(), Obj::Str(text) => repr_str(text), Obj::Bytes(bytes) => repr_bytes(bytes), other => format!("{other:?}") })
}

fn parse_int_text(text: &str) -> Option<BigInt> {
    let mut chars = py_strip(text).chars().peekable();
    let negative = chars.next_if(|&c| c == '-' || c == '+') == Some('-');
    let (mut digits, mut prev) = (String::new(), false);
    for c in chars {
        if c == '_' {
            if !prev {
                return None;
            }
            prev = false;
            continue;
        }
        let d = decimal_digit(c)?;
        digits.push((b'0' + d) as char);
        prev = true;
    }
    if digits.is_empty() || !prev {
        return None;
    }
    let value = BigInt::from_str(&digits).ok()?;
    Some(if negative { -value } else { value })
}

fn parse_int_bytes(bytes: &[u8]) -> Option<BigInt> {
    if bytes.iter().any(|b| !b.is_ascii()) {
        return None;
    }
    parse_int_text(&bytes.iter().map(|&b| b as char).collect::<String>())
}

fn to_int(obj: &Obj) -> Result<BigInt, String> {
    match obj {
        Obj::Bool(flag) => Ok((i64::from(*flag)).into()),
        Obj::Int(value) => Ok(value.clone()),
        Obj::Float(value) if value.is_nan() => Err("ValueError: cannot convert float NaN to integer".to_string()),
        Obj::Float(value) if value.is_infinite() => Err("OverflowError: cannot convert float infinity to integer".to_string()),
        Obj::Float(value) => BigInt::from_f64(value.trunc()).ok_or_else(|| "OverflowError: float too large to convert to integer".to_string()),
        Obj::Str(text) => parse_int_text(text).ok_or_else(|| format!("ValueError: invalid literal for int() with base 10: {}", repr_str(text))),
        Obj::Bytes(bytes) => parse_int_bytes(bytes).ok_or_else(|| format!("ValueError: invalid literal for int() with base 10: {}", repr_bytes(bytes))),
        other => Err(format!("TypeError: int() argument must be a string, a bytes-like object or a real number, not '{}'", type_name(other))),
    }
}

fn parse_float(text: &str) -> Option<f64> {
    let chars: Vec<char> = py_strip(text).chars().collect();
    let valid =
        !chars.is_empty() && chars.iter().enumerate().all(|(i, &c)| c != '_' || (i > 0 && i + 1 < chars.len() && chars[i - 1].is_ascii_digit() && chars[i + 1].is_ascii_digit()));
    let clean = valid.then(|| chars.iter().filter(|&&c| c != '_').map(|c| c.to_ascii_lowercase()).collect::<String>())?;
    let sign = if clean.starts_with('-') { -1.0 } else { 1.0 };
    let body = clean.strip_prefix('-').or_else(|| clean.strip_prefix('+')).unwrap_or(&clean);
    match body {
        "inf" | "infinity" => Some(sign * f64::INFINITY),
        "nan" => Some(f64::NAN),
        "" => None,
        _ => {
            let norm = if body.starts_with('.') {
                format!("0{body}")
            } else if body.ends_with('.') {
                format!("{body}0")
            } else {
                body.to_string()
            };
            norm.parse::<f64>().ok().map(|v| sign * v)
        }
    }
}

fn to_float(obj: &Obj) -> Result<f64, String> {
    match obj {
        Obj::Bool(flag) => Ok(if *flag { 1.0 } else { 0.0 }),
        Obj::Int(value) => value.to_f64().filter(|value| value.is_finite()).ok_or_else(|| "OverflowError: int too large to convert to float".to_string()),
        Obj::Float(value) => Ok(*value),
        Obj::Str(text) => parse_float(text).ok_or_else(|| format!("ValueError: could not convert string to float: {}", repr_str(text))),
        Obj::Bytes(bytes) => {
            let text = String::from_utf8_lossy(bytes);
            parse_float(&text).ok_or_else(|| format!("ValueError: could not convert string to float: {}", repr_bytes(bytes)))
        }
        other => Err(format!("TypeError: float() argument must be a string or a real number, not '{}'", type_name(other))),
    }
}

fn soft<T>(result: Result<T, String>) -> Result<Option<T>, String> {
    match result {
        Ok(value) => Ok(Some(value)),
        Err(error) if error.starts_with("TypeError: ") || error.starts_with("ValueError: ") => Ok(None),
        Err(error) => Err(error),
    }
}

fn is_num(obj: &Obj) -> bool {
    matches!(obj, Obj::Bool(_) | Obj::Int(_) | Obj::Float(_))
}

fn big(obj: &Obj) -> Option<BigInt> {
    match obj {
        Obj::Bool(flag) => Some((i64::from(*flag)).into()),
        Obj::Int(value) => Some(value.clone()),
        _ => None,
    }
}

fn as_f64(obj: &Obj) -> Result<f64, String> {
    match obj {
        Obj::Bool(flag) => Ok(if *flag { 1.0 } else { 0.0 }),
        Obj::Int(value) => value.to_f64().ok_or_else(|| "OverflowError: int too large to convert to float".to_string()),
        Obj::Float(value) => Ok(*value),
        // INFALLIBLE: every caller checks is_num before converting.
        _ => unreachable!(),
    }
}

fn cmp_big_float(value: &BigInt, float: f64) -> Option<Ordering> {
    if float.is_nan() {
        return None;
    }
    if float.is_infinite() {
        return Some(if float > 0.0 { Ordering::Less } else { Ordering::Greater });
    }
    let trunc = BigInt::from_f64(float.trunc())?;
    match value.cmp(&trunc) {
        Ordering::Equal => Some(if float.fract() > 0.0 {
            Ordering::Less
        } else if float.fract() < 0.0 {
            Ordering::Greater
        } else {
            Ordering::Equal
        }),
        ordering => Some(ordering),
    }
}

fn num_cmp(left: &Obj, right: &Obj) -> Option<Ordering> {
    match (left, right) {
        (Obj::Float(a), Obj::Float(b)) => {
            if a.is_nan() || b.is_nan() {
                None
            } else {
                a.partial_cmp(b)
            }
        }
        (Obj::Float(a), other) => cmp_big_float(&big(other)?, *a).map(Ordering::reverse),
        (other, Obj::Float(b)) => cmp_big_float(&big(other)?, *b),
        _ => Some(big(left)?.cmp(&big(right)?)),
    }
}

fn find_eq(items: &[Obj], needle: &Obj) -> Result<bool, String> {
    for item in items {
        if eq(needle, item)? {
            return Ok(true);
        }
    }
    Ok(false)
}

fn subset(left: &[Obj], right: &[Obj]) -> Result<bool, String> {
    for item in left {
        if !find_eq(right, item)? {
            return Ok(false);
        }
    }
    Ok(true)
}

fn cmp_ord(left: &Obj, right: &Obj, op: &str) -> Result<Option<Ordering>, String> {
    if is_num(left) && is_num(right) {
        return Ok(num_cmp(left, right));
    }
    let ordering = match (left, right) {
        (Obj::Str(a), Obj::Str(b)) => Some(a.cmp(b)),
        (Obj::Bytes(a), Obj::Bytes(b)) => Some(a.cmp(b)),
        (Obj::List(a), Obj::List(b)) => lex_cmp(a, b)?,
        (Obj::Tuple(a), Obj::Tuple(b)) => lex_cmp(a, b)?,
        (Obj::Set(a), Obj::Set(b)) => {
            let sub = subset(a, b)?;
            let sup = subset(b, a)?;
            match op {
                "<" if sub && a.len() < b.len() => Some(Ordering::Less),
                "<=" if sub => Some(Ordering::Equal),
                ">" if sup && a.len() > b.len() => Some(Ordering::Greater),
                ">=" if sup => Some(Ordering::Equal),
                _ => None,
            }
        }
        _ => {
            return Err(format!("TypeError: '{op}' not supported between instances of '{}' and '{}'", type_name(left), type_name(right)));
        }
    };
    Ok(ordering)
}

fn lex_cmp(left: &[Obj], right: &[Obj]) -> Result<Option<Ordering>, String> {
    for (a, b) in left.iter().zip(right.iter()) {
        if !eq(a, b)? {
            if lt(a, b)? {
                return Ok(Some(Ordering::Less));
            }
            if lt(b, a)? {
                return Ok(Some(Ordering::Greater));
            }
            return Ok(None);
        }
    }
    Ok(Some(left.len().cmp(&right.len())))
}

fn lt(left: &Obj, right: &Obj) -> Result<bool, String> {
    Ok(cmp_ord(left, right, "<")? == Some(Ordering::Less))
}

fn le(left: &Obj, right: &Obj) -> Result<bool, String> {
    Ok(matches!(cmp_ord(left, right, "<=")?, Some(Ordering::Less | Ordering::Equal)))
}

fn gt(left: &Obj, right: &Obj) -> Result<bool, String> {
    Ok(cmp_ord(left, right, ">")? == Some(Ordering::Greater))
}

fn ge(left: &Obj, right: &Obj) -> Result<bool, String> {
    Ok(matches!(cmp_ord(left, right, ">=")?, Some(Ordering::Greater | Ordering::Equal)))
}

fn seq_eq(a: &[Obj], b: &[Obj]) -> Result<bool, String> {
    if a.len() != b.len() {
        return Ok(false);
    }
    for (x, y) in a.iter().zip(b) {
        if !eq(x, y)? {
            return Ok(false);
        }
    }
    Ok(true)
}

fn eq(left: &Obj, right: &Obj) -> Result<bool, String> {
    if is_num(left) && is_num(right) {
        return Ok(num_cmp(left, right) == Some(Ordering::Equal));
    }
    match (left, right) {
        (Obj::None, Obj::None) => Ok(true),
        (Obj::Str(a), Obj::Str(b)) => Ok(a == b),
        (Obj::Bytes(a), Obj::Bytes(b)) => Ok(a == b),
        (Obj::List(a), Obj::List(b)) | (Obj::Tuple(a), Obj::Tuple(b)) => seq_eq(a, b),
        (Obj::Set(a), Obj::Set(b)) => Ok(a.len() == b.len() && subset(a, b)? && subset(b, a)?),
        (Obj::Dict(a), Obj::Dict(b)) => {
            if a.len() != b.len() {
                return Ok(false);
            }
            for (key, value) in a {
                let Some(index) = dict_find(b, key)? else {
                    return Ok(false);
                };
                if !eq(value, &b[index].1)? {
                    return Ok(false);
                }
            }
            Ok(true)
        }
        _ => Ok(false),
    }
}

fn ne(left: &Obj, right: &Obj) -> Result<bool, String> {
    Ok(!eq(left, right)?)
}

fn add(left: &Obj, right: &Obj) -> Result<Obj, String> {
    if is_num(left) && is_num(right) {
        if !matches!(left, Obj::Float(_))
            && !matches!(right, Obj::Float(_))
            && let (Some(a), Some(b)) = (big(left), big(right))
        {
            return Ok(Obj::Int(a + b));
        }
        return Ok(ff(as_f64(left)? + as_f64(right)?));
    }
    match (left, right) {
        (Obj::Str(a), Obj::Str(b)) => Ok(Obj::Str(format!("{a}{b}"))),
        (Obj::Str(_), other) => Err(format!("TypeError: can only concatenate str (not \"{}\") to str", type_name(other))),
        (Obj::List(a), Obj::List(b)) => Ok(Obj::List(a.iter().chain(b).cloned().collect())),
        (Obj::List(_), other) => Err(format!("TypeError: can only concatenate list (not \"{}\") to list", type_name(other))),
        (Obj::Tuple(a), Obj::Tuple(b)) => Ok(Obj::Tuple(a.iter().chain(b).cloned().collect())),
        (Obj::Tuple(_), other) => Err(format!("TypeError: can only concatenate tuple (not \"{}\") to tuple", type_name(other))),
        (Obj::Bytes(a), Obj::Bytes(b)) => Ok(Obj::Bytes(a.iter().chain(b).copied().collect())),
        _ => Err(format!("TypeError: unsupported operand type(s) for +: '{}' and '{}'", type_name(left), type_name(right))),
    }
}

fn iadd(left: &Obj, right: &Obj) -> Result<Obj, String> {
    let Obj::List(items) = left else {
        return add(left, right);
    };
    let extra: Vec<Obj> = match right {
        Obj::List(o) | Obj::Tuple(o) | Obj::Set(o) => o.clone(),
        Obj::Str(text) => text.chars().map(|c| Obj::Str(c.to_string())).collect(),
        Obj::Bytes(other) => other.iter().map(|b| ii(i64::from(*b))).collect(),
        Obj::Dict(entries) => entries.iter().map(|(key, _)| key.clone()).collect(),
        other => return Err(format!("TypeError: '{}' object is not iterable", type_name(other))),
    };
    Ok(Obj::List(items.iter().cloned().chain(extra).collect()))
}

macro_rules! numeric_bin {
    ($name:ident, $symbol:expr, $int:expr, $float:expr) => {
        fn $name(left: &Obj, right: &Obj) -> Result<Obj, String> {
            if !is_num(left) || !is_num(right) {
                return Err(format!("TypeError: unsupported operand type(s) for {}: '{}' and '{}'", $symbol, type_name(left), type_name(right)));
            }
            if !matches!(left, Obj::Float(_))
                && !matches!(right, Obj::Float(_))
                && let (Some(a), Some(b)) = (big(left), big(right))
            {
                return ($int)(a, b);
            }
            ($float)(as_f64(left)?, as_f64(right)?)
        }
    };
}

numeric_bin!(sub, "-", |a, b| Ok(Obj::Int(a - b)), |a, b| Ok(ff(a - b)));

numeric_bin!(mul, "*", |a, b| Ok(Obj::Int(a * b)), |a, b| Ok(ff(a * b)));

fn truediv(left: &Obj, right: &Obj) -> Result<Obj, String> {
    if !is_num(left) || !is_num(right) {
        return Err(format!("TypeError: unsupported operand type(s) for /: '{}' and '{}'", type_name(left), type_name(right)));
    }
    let a = as_f64(left)?;
    let b = as_f64(right)?;
    if b == 0.0 {
        return Err("ZeroDivisionError: division by zero".to_string());
    }
    Ok(ff(a / b))
}

numeric_bin!(
    floordiv,
    "//",
    |a: BigInt, b: BigInt| {
        if b.is_zero() {
            return Err("ZeroDivisionError: integer division or modulo by zero".to_string());
        }
        let residue = &a % &b;
        let signs_differ = a.is_negative() != b.is_negative();
        let mut quotient = a / &b;
        if !residue.is_zero() && signs_differ {
            quotient -= 1;
        }
        Ok(Obj::Int(quotient))
    },
    |a: f64, b: f64| {
        if b == 0.0 {
            return Err("ZeroDivisionError: float floor division by zero".to_string());
        }
        Ok(ff((a / b).floor()))
    }
);

numeric_bin!(
    modulo,
    "%",
    |a: BigInt, b: BigInt| {
        if b.is_zero() {
            return Err("ZeroDivisionError: integer division or modulo by zero".to_string());
        }
        let mut residue = &a % &b;
        if !residue.is_zero() && a.is_negative() != b.is_negative() {
            residue += b;
        }
        Ok(Obj::Int(residue))
    },
    |a: f64, b: f64| {
        if b == 0.0 {
            return Err("ZeroDivisionError: float modulo".to_string());
        }
        Ok(ff(a - (a / b).floor() * b))
    }
);

fn py_abs(obj: &Obj) -> Result<Obj, String> {
    match obj {
        Obj::Bool(flag) => Ok(ii(i64::from(*flag))),
        Obj::Int(value) => Ok(Obj::Int(value.abs())),
        Obj::Float(value) => Ok(ff(value.abs())),
        other => Err(format!("TypeError: bad operand type for abs(): '{}'", type_name(other))),
    }
}

fn dict_find(entries: &[(Obj, Obj)], key: &Obj) -> Result<Option<usize>, String> {
    for (index, (existing, _)) in entries.iter().enumerate() {
        if eq(existing, key)? {
            return Ok(Some(index));
        }
    }
    Ok(None)
}

fn dict_get_obj(target: &Obj, key: &Obj, default: Obj) -> Result<Obj, String> {
    let Obj::Dict(entries) = target else {
        return Err(format!("AttributeError: '{}' object has no attribute 'get'", type_name(target)));
    };
    match dict_find(entries, key)? {
        Some(index) => Ok(entries[index].1.clone()),
        None => Ok(default),
    }
}

fn dict_get(target: &Obj, key: &str, default: Obj) -> Result<Obj, String> {
    dict_get_obj(target, &si(key), default)
}

fn dict_items(target: &Obj) -> Result<Vec<(Obj, Obj)>, String> {
    match target {
        Obj::Dict(entries) => Ok(entries.clone()),
        other => Err(format!("AttributeError: '{}' object has no attribute 'items'", type_name(other))),
    }
}

fn dict_setdefault(target: &mut Obj, key: &Obj, default: Obj) -> Result<Obj, String> {
    let Obj::Dict(entries) = target else {
        return Err(format!("AttributeError: '{}' object has no attribute 'setdefault'", type_name(target)));
    };
    if let Some(index) = dict_find(entries, key)? {
        return Ok(entries[index].1.clone());
    }
    entries.push((key.clone(), default.clone()));
    Ok(default)
}

fn index_value(key: &Obj) -> Option<isize> {
    match key {
        Obj::Bool(flag) => Some(isize::from(*flag)),
        Obj::Int(value) => value.to_i64().and_then(|v| isize::try_from(v).ok()),
        _ => None,
    }
}

fn resolve_index(index: isize, len: usize) -> Option<usize> {
    let len = len as isize;
    let resolved = if index < 0 { len + index } else { index };
    (resolved >= 0 && resolved < len).then_some(resolved as usize)
}

fn seq_pos(len: usize, key: &Obj, kind: &str) -> Result<usize, String> {
    if let Some(index) = index_value(key) {
        resolve_index(index, len).ok_or_else(|| format!("IndexError: {kind} index out of range"))
    } else if matches!(key, Obj::Str(_)) {
        Err(format!("TypeError: {kind} indices must be integers or slices, not str"))
    } else {
        Err(format!("TypeError: {kind} indices must be integers or slices, not {}", type_name(key)))
    }
}

fn getitem(target: &Obj, key: &Obj) -> Result<Obj, String> {
    match target {
        Obj::Dict(entries) => match dict_find(entries, key)? {
            Some(index) => Ok(entries[index].1.clone()),
            None => Err(format!("KeyError: {}", obj_repr(key))),
        },
        Obj::List(items) => {
            let position = seq_pos(items.len(), key, "list")?;
            Ok(items[position].clone())
        }
        Obj::Tuple(items) => {
            let position = seq_pos(items.len(), key, "tuple")?;
            Ok(items[position].clone())
        }
        Obj::Str(text) => {
            if matches!(key, Obj::Str(_)) {
                return Err("TypeError: string indices must be integers, not 'str'".to_string());
            }
            let chars: Vec<char> = text.chars().collect();
            if let Some(index) = index_value(key) {
                resolve_index(index, chars.len()).map(|p| Obj::Str(chars[p].to_string())).ok_or_else(|| "IndexError: string index out of range".to_string())
            } else {
                Err(format!("TypeError: string indices must be integers, not '{}'", type_name(key)))
            }
        }
        Obj::Bytes(bytes) => {
            let position = seq_pos(bytes.len(), key, "byte")?;
            Ok(ii(i64::from(bytes[position])))
        }
        other => Err(format!("TypeError: '{}' object is not subscriptable", type_name(other))),
    }
}

fn setitem(target: &mut Obj, key: &Obj, value: Obj) -> Result<(), String> {
    match target {
        Obj::Dict(entries) => {
            match dict_find(entries, key)? {
                Some(index) => entries[index].1 = value,
                None => entries.push((key.clone(), value)),
            }
            Ok(())
        }
        Obj::List(items) => {
            let Some(index) = index_value(key) else {
                return Err(if matches!(key, Obj::Str(_)) {
                    "TypeError: list indices must be integers or slices, not str".to_string()
                } else {
                    format!("TypeError: list indices must be integers or slices, not {}", type_name(key))
                });
            };
            let Some(position) = resolve_index(index, items.len()) else {
                return Err("IndexError: list assignment index out of range".to_string());
            };
            items[position] = value;
            Ok(())
        }
        other => Err(format!("TypeError: '{}' object does not support item assignment", type_name(other))),
    }
}

fn contains(needle: &Obj, container: &Obj) -> Result<bool, String> {
    match container {
        Obj::Dict(entries) => Ok(dict_find(entries, needle)?.is_some()),
        Obj::List(items) | Obj::Tuple(items) | Obj::Set(items) => find_eq(items, needle),
        Obj::Str(text) => match needle {
            Obj::Str(part) => Ok(text.contains(part.as_str())),
            other => Err(format!("TypeError: 'in <string>' requires string as left operand, not {}", type_name(other))),
        },
        Obj::Bytes(bytes) => match needle {
            Obj::Bytes(part) => Ok(bytes.windows(part.len()).any(|w| w == part.as_slice()) || (part.is_empty() && bytes.is_empty())),
            _ => Ok(false),
        },
        other => Err(format!("TypeError: argument of type '{}' is not iterable", type_name(other))),
    }
}

fn py_min(left: Obj, right: Obj) -> Result<Obj, String> {
    if lt(&right, &left)? { Ok(right) } else { Ok(left) }
}

fn py_max(left: Obj, right: Obj) -> Result<Obj, String> {
    if gt(&right, &left)? { Ok(right) } else { Ok(left) }
}

fn clamp_obj(value: Obj, low: Obj, high: Obj) -> Result<Obj, String> {
    let coerced = match soft(to_int(&value))? {
        Some(value) => Obj::Int(value),
        None => low.clone(),
    };
    py_max(low, py_min(high, coerced)?)
}

fn score_entry(entry: &Obj) -> Result<f64, String> {
    if !truthy(entry) {
        return Ok(0.0);
    }
    let count = dict_get(entry, "count", ii(0))?;
    if le(&count, &ii(0))? {
        return Ok(0.0);
    }
    let errors = dict_get(entry, "errors", ii(0))?;
    let denominator = py_max(ii(1), dict_get(entry, "count", ii(1))?)?;
    let err_rate = truediv(&errors, &denominator)?;
    let mbps = to_float(&dict_get(entry, "mbps", ff(0.0))?)?;
    let scaled = mul(&ff(0.25), &err_rate)?;
    let capped = py_min(ff(0.5), scaled)?;
    let factor = sub(&ff(1.0), &capped)?;
    Ok(mbps * as_f64(&factor)?)
}

fn best_key(value: &Obj) -> Result<Obj, String> {
    let diff = sub(value, &ii(DEFAULT_START))?;
    let magnitude = py_abs(&diff)?;
    Ok(Obj::Tuple(vec![magnitude, value.clone()]))
}

fn best_n(stats: &Obj, default: Obj) -> Result<Obj, String> {
    let mut scored: Vec<(Obj, f64)> = Vec::new();
    for (key, entry) in dict_items(stats)? {
        let count = dict_get(&entry, "count", ii(0))?;
        if gt(&count, &ii(0))? {
            scored.push((key, score_entry(&entry)?));
        }
    }
    if scored.is_empty() {
        return Ok(default);
    }
    let mut top = scored[0].1;
    for &(_, score) in &scored[1..] {
        if score > top {
            top = score;
        }
    }
    let threshold = top * 0.97;
    let near: Vec<Obj> = scored.iter().filter(|(_, score)| *score >= threshold).map(|(key, _)| key.clone()).collect();
    if near.is_empty() {
        return Err("ValueError: min() iterable argument is empty".to_string());
    }
    let mut chosen = near[0].clone();
    let mut chosen_key = best_key(&chosen)?;
    for candidate in &near[1..] {
        let key = best_key(candidate)?;
        if lt(&key, &chosen_key)? {
            chosen = candidate.clone();
            chosen_key = key;
        }
    }
    Ok(chosen)
}

fn untested_or_stale(stats: &Obj, n: &Obj, prefer: bool, is_reprobe: bool, cycle: &Obj) -> Result<bool, String> {
    let entry = dict_get_obj(stats, n, Obj::None)?;
    if matches!(entry, Obj::None) {
        return Ok(true);
    }
    if !is_reprobe {
        return Ok(false);
    }
    let remainder = modulo(cycle, &ii(2))?;
    let even = eq(&remainder, &ii(0))?;
    Ok(even == prefer)
}

fn get_s(obj: &Obj, key: &str) -> Result<Obj, String> {
    getitem(obj, &si(key))
}

fn set_s(obj: &mut Obj, key: &str, value: Obj) -> Result<(), String> {
    setitem(obj, &si(key), value)
}

fn decide_body(table: &mut Obj, stats: &mut Obj, used: &Obj, cap: &Obj, floor: Obj, speed: f64, errors: &Obj) -> Result<Obj, String> {
    if speed <= SPEED_EPS_BPS {
        if gt(errors, &ii(0))? {
            let mut entry = dict_get_obj(stats, used, Obj::None)?;
            if truthy(&entry) {
                let current = dict_get(&entry, "errors", ii(0))?;
                set_s(&mut entry, "errors", add(&current, &ii(1))?)?;
                setitem(stats, used, entry)?;
            }
            return py_max(floor, floordiv(used, &ii(2))?);
        }
        return Ok(used.clone());
    }
    let default = Obj::Dict(vec![(si("mbps"), ff(0.0)), (si("count"), ii(0)), (si("errors"), ii(0))]);
    let mut entry = dict_setdefault(stats, used, default)?;
    let mbps = speed / MIB_F64;
    let entry_result: Result<(), String> = (|| {
        let count = add(&get_s(&entry, "count")?, &ii(1))?;
        set_s(&mut entry, "count", count)?;
        let count = get_s(&entry, "count")?;
        let alpha = py_max(ff(EWMA_ALPHA), truediv(&ff(1.0), &count)?)?;
        let check = get_s(&entry, "count")?;
        let new_mbps = if eq(&check, &ii(1))? {
            ff(mbps)
        } else {
            let previous = get_s(&entry, "mbps")?;
            add(&mul(&alpha, &ff(mbps))?, &mul(&sub(&ff(1.0), &alpha)?, &previous)?)?
        };
        set_s(&mut entry, "mbps", new_mbps)?;
        if gt(errors, &ii(0))? {
            let current = dict_get(&entry, "errors", ii(0))?;
            set_s(&mut entry, "errors", add(&current, &ii(1))?)?;
        }
        Ok(())
    })();
    let sync_result = setitem(stats, used, entry.clone());
    entry_result?;
    sync_result?;
    let samples = iadd(&get_s(table, "samples")?, &ii(1))?;
    set_s(table, "samples", samples)?;
    if ge(errors, &ii(4))? {
        return py_max(floor, floordiv(used, &ii(2))?);
    }
    if ge(errors, &ii(2))? {
        return py_max(floor, sub(used, &ii(STEP))?);
    }
    let best = py_min(cap.clone(), best_n(stats, used.clone())?)?;
    let best_score = score_entry(&dict_get_obj(stats, &best, Obj::Dict(vec![]))?)?;
    let up = py_min(cap.clone(), add(&best, &ii(STEP))?)?;
    let down = py_max(py_min(cap.clone(), py_max(floor.clone(), ii(4))?)?, sub(&best, &ii(STEP))?)?;
    let samples = get_s(table, "samples")?;
    let cycle = floordiv(&samples, &ii(REPROBE_EVERY))?;
    let is_reprobe = eq(&modulo(&samples, &ii(REPROBE_EVERY))?, &ii(0))?;
    if eq(used, &best)? {
        if ne(used, &up)? && untested_or_stale(stats, &up, true, is_reprobe, &cycle)? {
            return Ok(up);
        }
        if ne(used, &down)? && untested_or_stale(stats, &down, false, is_reprobe, &cycle)? {
            return Ok(down);
        }
    }
    if gt(used, &best)? && score_entry(&entry)? < best_score * CLEARLY_BETTER {
        let alternative = ne(&down, &best)? && !contains(&down, stats)?;
        return Ok(if alternative { down } else { best });
    }
    if lt(used, &best)? && score_entry(&entry)? < best_score * CLEARLY_BETTER {
        return Ok(best);
    }
    Ok(best)
}

fn decide_obj(table: &mut Obj, used_raw: &Obj, speed_raw: &Obj, cap_raw: &Obj, errors: &Obj) -> Result<Obj, String> {
    let cap = clamp_obj(cap_raw.clone(), ii(1), ii(MAX_CONCURRENCY))?;
    let cap_int = match &cap {
        Obj::Int(value) => value.to_i64().unwrap_or(MAX_CONCURRENCY),
        _ => MAX_CONCURRENCY,
    };
    let floor = if cap_int >= MIN_CONCURRENCY { ii(MIN_CONCURRENCY) } else { ii(1) };
    let used = clamp_obj(used_raw.clone(), ii(1), cap.clone())?;
    let mut stats = get_s(table, "stats")?;
    let speed = to_float(speed_raw)?;
    let result = decide_body(table, &mut stats, &used, &cap, floor, speed, errors);
    let sync = set_s(table, "stats", stats);
    match (result, sync) {
        (Ok(value), Ok(())) => Ok(value),
        (Ok(_), Err(error)) => Err(error),
        (Err(error), _) => Err(error),
    }
}

/// Port of `clamp` (`src/utils/auto_tune.py:63`).
pub fn clamp(value: Value, low: Value, high: Value) -> Result<Value, String> {
    Ok(to_val(&clamp_obj(from_val(&value), from_val(&low), from_val(&high))?))
}

/// Port of `should_learn` (`src/utils/auto_tune.py:106`).
///
/// `seconds` defaults to `None` in the source.
pub fn should_learn(wire_bytes: Value, seconds: Option<Value>) -> Result<bool, String> {
    let Some(wire) = soft(to_float(&from_val(&wire_bytes)))? else {
        return Ok(false);
    };
    if wire < MIN_WIRE_BYTES_FOR_LEARNING {
        return Ok(false);
    }
    let Some(seconds) = seconds else {
        return Ok(true);
    };
    if seconds.is_null() {
        return Ok(true);
    }
    let Some(duration) = soft(to_float(&from_val(&seconds)))? else {
        return Ok(false);
    };
    Ok(duration >= MIN_SECONDS_FOR_LEARNING)
}

pub fn decide_next(table: &mut Value, used_n: Value, speed_bps: Value, cap: Value, errors: Option<Value>) -> Result<Value, String> {
    let mut table_obj = from_val(table);
    let used = from_val(&used_n);
    let speed = from_val(&speed_bps);
    let cap = from_val(&cap);
    let errors = match errors {
        None => ii(0),
        Some(value) => from_val(&value),
    };
    let result = decide_obj(&mut table_obj, &used, &speed, &cap, &errors);
    *table = to_val(&table_obj);
    Ok(to_val(&result?))
}

fn find_index(target: &Obj, needle: &str) -> Result<usize, String> {
    match target {
        Obj::Str(text) => text.find(needle).map(|byte_index| text[..byte_index].chars().count()).ok_or_else(|| "ValueError: substring not found".to_string()),
        Obj::List(items) | Obj::Tuple(items) => {
            let wanted = si(needle);
            for (index, item) in items.iter().enumerate() {
                if eq(item, &wanted)? {
                    return Ok(index);
                }
            }
            Err("ValueError: value not in sequence".to_string())
        }
        Obj::Bytes(_) => Err("TypeError: argument should be integer or bytes-like object, not 'str'".to_string()),
        other => Err(format!("AttributeError: '{}' object has no attribute 'index'", type_name(other))),
    }
}

fn caught_cmd_error(error: &str) -> bool {
    ["ValueError: ", "IndexError: ", "TypeError: "].iter().any(|prefix| error.starts_with(prefix))
}

pub fn get_cmd_concurrency(cmd: Value, default: Option<Value>) -> Result<Value, String> {
    let fallback = match default {
        None => ii(8),
        Some(value) => from_val(&value),
    };
    let target = from_val(&cmd);
    let result: Result<Obj, String> = (|| {
        let index = find_index(&target, "-max-downloads")?;
        let next = getitem(&target, &ii(index as i64 + 1))?;
        Ok(Obj::Int(to_int(&next)?))
    })();
    match result {
        Ok(value) => Ok(to_val(&value)),
        Err(error) if caught_cmd_error(&error) => Ok(to_val(&fallback)),
        Err(error) => Err(error),
    }
}

/// Port of `set_cmd_concurrency` (`src/utils/auto_tune.py:394`).
///
/// The original changes `cmd` in place: this port takes it by `&mut` and must leave it as original does.
pub fn set_cmd_concurrency(cmd: &mut Value, value: Value) -> Result<bool, String> {
    let mut target = from_val(cmd);
    let value = from_val(&value);
    let result: Result<bool, String> = (|| {
        let Some(parsed) = soft(to_int(&value))? else {
            return Ok(false);
        };
        let index = match find_index(&target, "-max-downloads") {
            Ok(index) => index,
            Err(error) if caught_cmd_error(&error) => return Ok(false),
            Err(error) => return Err(error),
        };
        match &mut target {
            Obj::List(items) => {
                let Some(position) = resolve_index(index as isize + 1, items.len()) else {
                    return Ok(false);
                };
                items[position] = Obj::Str(parsed.to_string());
                Ok(true)
            }
            Obj::Str(_) | Obj::Tuple(_) | Obj::Bytes(_) => Ok(false),
            other => Err(format!("TypeError: '{}' object does not support item assignment", type_name(other))),
        }
    })();
    if let Ok(true) = result {
        *cmd = to_val(&target);
    }
    result
}

fn format_fixed(value: f64, digits: usize) -> String {
    if value.is_nan() {
        "nan".to_string()
    } else if value.is_infinite() {
        if value > 0.0 { "inf".to_string() } else { "-inf".to_string() }
    } else {
        format!("{value:.digits$}")
    }
}

fn format_number_fixed(obj: &Obj, digits: usize) -> Result<String, String> {
    match obj {
        Obj::Bool(flag) => Ok(if *flag { "1" } else { "0" }.to_string()),
        Obj::Int(value) => {
            let float = value.to_f64().ok_or_else(|| "OverflowError: int too large to convert to float".to_string())?;
            Ok(format_fixed(float, digits))
        }
        Obj::Float(value) => Ok(format_fixed(*value, digits)),
        other => Err(format!("TypeError: unsupported format string passed to {}.__format__", type_name(other))),
    }
}

fn division_speed(obj: &Obj) -> Result<f64, String> {
    match obj {
        Obj::Int(value) => value.to_f64().filter(|v| v.is_finite()).ok_or_else(|| "OverflowError: integer division result too large for a float".to_string()),
        other => as_f64(other),
    }
}

pub fn format_speed(bps: Value) -> Result<String, String> {
    let obj = from_val(&bps);
    if lt(&obj, &ii(1024))? {
        return Ok(format!("{} B/s", format_number_fixed(&obj, 0)?));
    }
    if lt(&obj, &ii(1024 * 1024))? {
        let value = division_speed(&obj)? / 1024.0;
        return Ok(format!("{} KB/s", format_fixed(value, 2)));
    }
    let value = division_speed(&obj)? / MIB_F64;
    Ok(format!("{} MB/s", format_fixed(value, 2)))
}
