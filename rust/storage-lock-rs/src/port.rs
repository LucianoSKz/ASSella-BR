//! The Rust port of `src/ui/dialogs/storage_lock.py`.
//!
//! Return `Err` where the source throws or raises: the caller gets an error there too.

#![forbid(unsafe_code)]

// CPython `posixpath.normpath`.
fn normpath(path: &str) -> String {
    if path.is_empty() {
        return ".".to_string();
    }
    let initial_slashes: usize = if path.starts_with("//") && !path.starts_with("///") {
        2
    } else if path.starts_with('/') {
        1
    } else {
        0
    };
    let mut comps: Vec<&str> = Vec::new();
    for comp in path.split('/') {
        if comp.is_empty() || comp == "." {
            continue;
        }
        if comp != ".." || (initial_slashes == 0 && comps.is_empty()) || comps.last() == Some(&"..")
        {
            comps.push(comp);
        } else if !comps.is_empty() {
            comps.pop();
        }
    }
    let joined = comps.join("/");
    if initial_slashes > 0 {
        let result = format!("{}{}", "/".repeat(initial_slashes), joined);
        return result;
    }
    if joined.is_empty() {
        ".".to_string()
    } else {
        joined
    }
}

/// Port of `_shorten_path` (`src/ui/dialogs/storage_lock.py:83`).
pub fn _shorten_path(path_str: String) -> Result<String, String> {
    if path_str.is_empty() {
        return Ok(String::new());
    }
    let p = normpath(&path_str);
    let parts: Vec<&str> = p.split('/').filter(|part| !part.is_empty()).collect();
    if parts.len() > 2 {
        if p.starts_with('/') {
            return Ok(format!("/{}/{}/..", parts[0], parts[1]));
        }
        return Ok(format!("{}/{}/..", parts[0], parts[1]));
    }
    Ok(p)
}
