//! The Rust port of `src/utils/branch_helpers.py`.
//!
//! Replace each `unimplemented!` with the port of the source function. Return `Err` where
//! the source throws or raises: the caller gets an error there too. After changing a
//! signature, run `rust-anything refresh` to regenerate the bindings. `rust-anything diff` checks
//! behavior against what the source recorded.

#![forbid(unsafe_code)]

/// Python `_EMPTY_GIDS` membership by `==`: `None`, `""`, `0` and `"0"` are empty.
/// `False == 0` in Python, so `false` is also empty; `true` is not.
fn is_empty_gid(gid: &serde_json::Value) -> bool {
    match gid {
        serde_json::Value::Null => true,
        serde_json::Value::Bool(b) => !b,
        serde_json::Value::String(s) => s.is_empty() || s == "0",
        serde_json::Value::Number(n) => n.as_f64() == Some(0.0),
        _ => false,
    }
}

/// Signed exponent digits with a sign and at least two digits (Python `1e+21`, `1e-05`).
fn py_exponent(e: i32) -> String {
    if e < 0 {
        format!("e-{:02}", -e)
    } else {
        format!("e+{:02}", e)
    }
}

/// Shortest round-trip float repr and Python exponent thresholds: decimal when
/// `1e-4 <= |x| < 1e16`, scientific otherwise. `1.0` keeps the `.0` suffix.
fn py_float_repr(x: f64) -> String {
    if x.is_nan() {
        return "nan".to_string();
    }
    if x.is_infinite() {
        return if x > 0.0 {
            "inf".to_string()
        } else {
            "-inf".to_string()
        };
    }
    let neg = x.is_sign_negative() && !(x == 0.0);
    if x == 0.0 {
        return if neg {
            "-0.0".to_string()
        } else {
            "0.0".to_string()
        };
    }

    // Rust short scientific form `d.dddde±X` carries the shortest digits and the
    // exact decimal exponent of the first digit.
    let sci = format!("{:e}", x.abs());
    let (mant, exp_str) = sci.split_once('e').unwrap_or((sci.as_str(), "0"));
    let exp: i32 = exp_str.parse().unwrap_or(0);
    let digits: String = mant.chars().filter(|c| *c != '.').collect();
    let digits = digits.trim_end_matches('0');
    let digits = if digits.is_empty() { "0" } else { digits };

    let body = if !(-4..16).contains(&exp) {
        let mut out = String::from(&digits[..1]);
        let rest = &digits[1..];
        if !rest.is_empty() {
            out.push('.');
            out.push_str(rest);
        }
        out.push_str(&py_exponent(exp));
        out
    } else {
        // Decimal form: first digit sits at position `exp + 1` relative to the point.
        let point_pos = exp + 1;
        if point_pos <= 0 {
            let mut out = String::from("0.");
            for _ in 0..(-point_pos) {
                out.push('0');
            }
            out.push_str(digits);
            out
        } else {
            let plen = point_pos as usize;
            if plen >= digits.len() {
                let mut out = digits.to_string();
                for _ in 0..(plen - digits.len()) {
                    out.push('0');
                }
                out.push_str(".0");
                out
            } else {
                let mut out = String::from(&digits[..plen]);
                out.push('.');
                out.push_str(&digits[plen..]);
                out
            }
        }
    };

    if neg { format!("-{body}") } else { body }
}

/// Python `str()` on the values this function can produce: strings stay the same,
/// ints become decimal, floats follow repr, bools are `True`/`False` and `None` is
/// `None`. Lists and dicts get a Python-ish single-quoted repr.
fn py_string(value: &serde_json::Value) -> String {
    match value {
        serde_json::Value::Null => "None".to_string(),
        serde_json::Value::Bool(true) => "True".to_string(),
        serde_json::Value::Bool(false) => "False".to_string(),
        serde_json::Value::String(s) => s.clone(),
        serde_json::Value::Number(n) => {
            if let Some(i) = n.as_i64() {
                i.to_string()
            } else if let Some(u) = n.as_u64() {
                u.to_string()
            } else {
                py_float_repr(n.as_f64().unwrap_or(0.0))
            }
        }
        serde_json::Value::Array(items) => {
            let inner: Vec<String> = items
                .iter()
                .map(|v| match v {
                    serde_json::Value::String(s) => format!("'{}'", s),
                    _ => py_string(v),
                })
                .collect();
            format!("[{}]", inner.join(", "))
        }
        serde_json::Value::Object(map) => {
            let inner: Vec<String> = map
                .iter()
                .map(|(k, v)| {
                    let ks = format!("'{}'", k);
                    let vs = match v {
                        serde_json::Value::String(s) => format!("'{}'", s),
                        _ => py_string(v),
                    };
                    format!("{}: {}", ks, vs)
                })
                .collect();
            format!("{{{}}}", inner.join(", "))
        }
    }
}

/// Port of `resolve_branch_manifest_gid` (`src/utils/branch_helpers.py:24`).
///
/// `allow_public_fallback` defaults to `False` in the source.
pub fn resolve_branch_manifest_gid(
    depot_info: serde_json::Value,
    branch: String,
    allow_public_fallback: bool,
) -> Result<Option<String>, String> {
    let depot_info = match depot_info {
        serde_json::Value::Object(map) => map,
        _ => return Ok(None),
    };

    let branch = if branch.is_empty() {
        "public".to_string()
    } else {
        branch
    };
    let manifests = depot_info
        .get("manifests")
        .and_then(serde_json::Value::as_object);

    if let Some(manifests) = manifests
        && let Some(entry) = manifests.get(&branch)
    {
        let gid = match entry {
            serde_json::Value::Object(entry_map) => {
                entry_map.get("gid").unwrap_or(&serde_json::Value::Null)
            }
            other => other,
        };
        if !is_empty_gid(gid) {
            return Ok(Some(py_string(gid)));
        }
    }

    if branch == "public" || allow_public_fallback {
        let mut public_gid = depot_info
            .get("manifest_id")
            .cloned()
            .unwrap_or(serde_json::Value::Null);
        if is_empty_gid(&public_gid)
            && let Some(manifests) = manifests
            && let Some(entry) = manifests.get("public")
        {
            public_gid = match entry {
                serde_json::Value::Object(entry_map) => entry_map
                    .get("gid")
                    .cloned()
                    .unwrap_or(serde_json::Value::Null),
                other => other.clone(),
            };
        }
        if !is_empty_gid(&public_gid) {
            return Ok(Some(py_string(&public_gid)));
        }
    }

    Ok(None)
}
