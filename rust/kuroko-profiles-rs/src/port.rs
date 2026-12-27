//! The Rust port of `src/utils/kuroko/profiles.py`.
//!
//! Return `Err` where the source throws or raises: the caller gets an error there too.

#![forbid(unsafe_code)]

use std::path::{Path, PathBuf};

use serde_json::Value;

fn marker_path(value: &Value) -> Option<PathBuf> {
    let inner = value.get("$path")?;
    if let Some(text) = inner.as_str() {
        return Some(PathBuf::from(text));
    }
    let bytes = inner.get("$bytes")?.as_array()?;
    let bytes: Vec<u8> = bytes
        .iter()
        .filter_map(Value::as_u64)
        .map(|byte| byte as u8)
        .collect();
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStringExt;
        Some(PathBuf::from(std::ffi::OsString::from_vec(bytes)))
    }
    #[cfg(not(unix))]
    {
        Some(PathBuf::from(String::from_utf8_lossy(&bytes).into_owned()))
    }
}

// `Path.is_file()`/`os.path.isfile`: a regular file after following symlinks.
fn is_regular_file(path: &Path) -> bool {
    std::fs::metadata(path)
        .map(|meta| meta.is_file())
        .unwrap_or(false)
}

// `read_text(encoding="utf-8", errors="replace")`, errors as `None`.
fn read_text(path: &Path) -> Option<String> {
    let raw = std::fs::read(path).ok()?;
    Some(String::from_utf8_lossy(&raw).into_owned())
}

fn path_content(path: &Path) -> Option<String> {
    if !is_regular_file(path) {
        return None;
    }
    read_text(path)
}

/// Port of `validate_wireguard_config` (`src/utils/kuroko/profiles.py:16`).
pub fn validate_wireguard_config(config_text_or_path: Value) -> Result<bool, String> {
    let content = if let Some(path) = marker_path(&config_text_or_path) {
        match path_content(&path) {
            Some(content) => content,
            None => return Ok(false),
        }
    } else if let Some(text) = config_text_or_path.as_str() {
        if !text.contains('\n') {
            if let Some(content) = path_content(Path::new(text)) {
                content
            } else {
                text.to_string()
            }
        } else {
            text.to_string()
        }
    } else {
        return Ok(false);
    };
    let lower = content.to_lowercase();
    Ok(lower.contains("[interface]") && lower.contains("[peer]"))
}
