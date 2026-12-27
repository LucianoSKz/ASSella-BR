//! The Rust port of `src/utils/yaml/slssteam.py` (`ensure_smart_tickets_enabled`).
//!
//! Return `Err` where the source throws or raises: the caller gets an error there too.

#![forbid(unsafe_code)]

/// Port of `ensure_smart_tickets_enabled` (`src/utils/yaml/slssteam.py:138`).
///
/// Upstream SLSsteam removed SmartTickets; the source accepts the arguments,
/// logs and always returns True.
pub fn ensure_smart_tickets_enabled(
    config_path: Option<std::path::PathBuf>,
    enable: bool,
) -> Result<bool, String> {
    let _ = (&config_path, &enable);
    Ok(true)
}
