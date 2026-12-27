//! The Rust port of `src/utils/desktop_shortcuts.py` (platform probe).
//!
//! Return `Err` where the source throws or raises: the caller gets an error there too.

#![forbid(unsafe_code)]

/// Port of `supported` (`src/utils/desktop_shortcuts.py:28`).
pub fn supported() -> Result<bool, String> {
    Ok(std::env::consts::OS == "linux")
}
