//! The Rust port of `src/utils/kuroko/pool.py`.
//!
//! Return `Err` where the source throws or raises: the caller gets an error there too.

#![forbid(unsafe_code)]

fn py_strip(text: &str) -> &str {
    text.trim_matches(|c: char| c.is_whitespace() || matches!(c as u32, 0x1c..=0x1f))
}

// Mirrors `NETWORK_ERROR_SIGNATURES` in `src/utils/kuroko/pool.py`.
const NETWORK_ERROR_SIGNATURES: [&str; 16] = [
    "ratelimitexceeded",
    "429",
    "httprequestexception",
    "socketexception",
    "connection reset",
    "timed out",
    "timeout",
    "unable to connect to the remote server",
    "proxy error",
    "econnrefused",
    "econnreset",
    "broken pipe",
    "eof reached",
    "network is unreachable",
    "host is unreachable",
    "connection closed abruptly",
];

/// Port of `is_network_or_proxy_error` (`src/utils/kuroko/pool.py:71`).
pub fn is_network_or_proxy_error(error_text: Option<String>) -> Result<bool, String> {
    let text = error_text.unwrap_or_default();
    if text.is_empty() {
        return Ok(false);
    }
    let lower = text.to_lowercase();
    if lower.contains("accessdenied")
        || lower.contains("bad decryption key")
        || lower.contains("missing depot key")
    {
        return Ok(false);
    }
    Ok(NETWORK_ERROR_SIGNATURES
        .iter()
        .any(|sig| lower.contains(sig)))
}

/// Port of `_normalize_proxy_url` (`src/utils/kuroko/pool.py:85`).
pub fn _normalize_proxy_url(url: Option<String>) -> Result<String, String> {
    let raw = url.unwrap_or_default();
    let trimmed = py_strip(&raw);
    if trimmed.is_empty() {
        return Ok(trimmed.to_string());
    }
    if !trimmed.contains("://") {
        return Ok(format!("socks5h://{trimmed}"));
    }
    let lower = trimmed.to_lowercase();
    if lower.starts_with("socks5://") {
        return Ok(format!("socks5h://{}", &trimmed["socks5://".len()..]));
    }
    if lower.starts_with("socks4://") {
        return Ok(format!("socks4a://{}", &trimmed["socks4://".len()..]));
    }
    Ok(trimmed.to_string())
}
