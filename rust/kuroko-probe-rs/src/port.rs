//! The Rust port of `src/utils/kuroko/probe.py`.
//!
//! Return `Err` where the source throws or raises: the caller gets an error there too.

#![forbid(unsafe_code)]

fn py_splitlines(text: &str) -> Vec<String> {
    let mut lines = Vec::new();
    let mut current = String::new();
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\r' {
            if chars.peek() == Some(&'\n') {
                chars.next();
            }
            lines.push(std::mem::take(&mut current));
        } else if matches!(
            c,
            '\n' | '\u{0b}'
                | '\u{0c}'
                | '\u{1c}'
                | '\u{1d}'
                | '\u{1e}'
                | '\u{85}'
                | '\u{2028}'
                | '\u{2029}'
        ) {
            lines.push(std::mem::take(&mut current));
        } else {
            current.push(c);
        }
    }
    if !current.is_empty() {
        lines.push(current);
    }
    lines
}

/// Port of `_parse_cf_trace` (`src/utils/kuroko/probe.py:38`).
pub fn _parse_cf_trace(trace_text: String) -> Result<String, String> {
    let mut ip = "unknown".to_string();
    let mut loc = String::new();
    let mut warp = String::new();
    for line in py_splitlines(&trace_text) {
        if let Some(rest) = line.strip_prefix("ip=") {
            ip = rest.to_string();
        } else if let Some(rest) = line.strip_prefix("loc=") {
            loc = rest.to_string();
        } else if let Some(rest) = line.strip_prefix("warp=") {
            warp = rest.to_string();
        }
    }
    let tag = if warp == "on" {
        "Cloudflare WARP"
    } else {
        "Cloudflare Edge"
    };
    let suffix = if loc.is_empty() {
        String::new()
    } else {
        format!(" - {loc}")
    };
    Ok(format!("{ip} ({tag}{suffix})"))
}
