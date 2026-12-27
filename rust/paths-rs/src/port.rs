//! The Rust port of `src/utils/paths.py` (system path blacklist).
//!
//! Return `Err` where the source throws or raises: the caller gets an error there too.

#![forbid(unsafe_code)]

use serde_json::Value;

fn py_isspace(c: char) -> bool {
    c.is_whitespace() || ('\u{1c}'..='\u{1f}').contains(&c)
}

fn is_blacklisted(raw_str: &str) -> bool {
    if raw_str == "/tmp"
        || raw_str == "/var/tmp"
        || raw_str == "/proc"
        || raw_str == "/sys"
        || raw_str == "/dev"
        || raw_str == "/"
    {
        return true;
    }
    if raw_str.starts_with("/tmp/")
        || raw_str.starts_with("/var/tmp/")
        || raw_str.starts_with("/proc/")
        || raw_str.starts_with("/sys/")
        || raw_str.starts_with("/dev/")
    {
        return true;
    }
    raw_str.contains("/.mount_")
}

/// `Path(clean).expanduser()` then `.resolve()`.
///
/// ponytail: resolves relative paths against the process cwd and collapses `.`/`..`;
/// symlinks in the existing prefix are not followed (Python `Path.resolve` does).
fn py_resolve(clean: &str) -> String {
    let expanded = if clean == "~" {
        std::env::var("HOME").unwrap_or_default()
    } else if let Some(rest) = clean.strip_prefix("~/") {
        format!("{}/{}", std::env::var("HOME").unwrap_or_default(), rest)
    } else {
        clean.to_string()
    };
    let joined = if expanded.starts_with('/') {
        expanded
    } else {
        let cwd = std::env::current_dir()
            .map(|p| p.to_string_lossy().into_owned())
            .unwrap_or_default();
        if cwd == "/" {
            format!("/{expanded}")
        } else {
            format!("{cwd}/{expanded}")
        }
    };
    let mut parts: Vec<&str> = Vec::new();
    for part in joined.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            p => parts.push(p),
        }
    }
    format!("/{}", parts.join("/"))
}

/// Port of `is_blacklisted_system_path` (`src/utils/paths.py:122`).
pub fn is_blacklisted_system_path(path: Value) -> Result<bool, String> {
    let Some(path) = path.as_str() else {
        return Ok(true);
    };
    if path.is_empty() {
        return Ok(true);
    }
    let clean = path.trim_matches(py_isspace);
    if clean.is_empty() {
        return Ok(true);
    }
    if is_blacklisted(clean) {
        return Ok(true);
    }
    let resolved = py_resolve(clean);
    Ok(is_blacklisted(&resolved))
}

/// Port of `is_valid_download_directory` (`src/utils/paths.py:179`).
///
/// ponytail: directory existence (`Path.is_dir`) is checked on the resolved path;
/// symlinks in the existing prefix are not followed.
pub fn is_valid_download_directory(path: Value) -> Result<bool, String> {
    let Some(path) = path.as_str() else {
        return Ok(false);
    };
    if path.is_empty() {
        return Ok(false);
    }
    let clean = path.trim_matches(py_isspace);
    if clean.is_empty() || is_blacklisted(clean) {
        return Ok(false);
    }
    let resolved = py_resolve(clean);
    if is_blacklisted(&resolved) {
        return Ok(false);
    }
    Ok(std::path::Path::new(&resolved).is_dir())
}
