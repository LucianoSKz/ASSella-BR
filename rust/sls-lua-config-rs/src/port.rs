//! The Rust port of `src/utils/sls_lua_config.py`.
//!
//! Return `Err` where the source throws or raises: the caller gets an error there too.

#![forbid(unsafe_code)]

fn py_isspace(c: char) -> bool {
    c.is_whitespace() || ('\u{1c}'..='\u{1f}').contains(&c)
}

/// Port of `escape_lua_string` (`src/utils/sls_lua_config.py:66`).
pub fn escape_lua_string(val: String) -> Result<String, String> {
    Ok(val
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', "\\n")
        .replace('\r', "\\r")
        .replace('\t', "\\t")
        .replace('\0', "\\0"))
}

/// Port of `is_valid_hubcap_key` (`src/utils/sls_lua_config.py:219`).
pub fn is_valid_hubcap_key(key: String) -> Result<bool, String> {
    if key.is_empty() {
        return Ok(false);
    }
    let k = key.trim_matches(py_isspace);
    if k.chars().count() < 8 || k.chars().any(py_isspace) {
        return Ok(false);
    }
    Ok(k.chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-'))
}
