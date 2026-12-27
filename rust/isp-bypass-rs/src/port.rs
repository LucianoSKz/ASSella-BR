//! The Rust port of `src/utils/isp_bypass.py` (pure URL/error helpers).
//!
//! Return `Err` where the source throws or raises: the caller gets an error there too.

#![forbid(unsafe_code)]

/// Port of `get_default_wirecutter_endpoint` (`src/utils/isp_bypass.py:233`).
pub fn get_default_wirecutter_endpoint() -> Result<String, String> {
    // The embedded base85 secret decodes to this literal endpoint; fallback matches too.
    Ok("https://rapid-thunder-fba1wirecutter.7ucking.workers.dev".to_string())
}
