//! The Rust port of `src/utils/release_gate.py`.
//!
//! Return `Err` where the source throws or raises: the caller gets an error there too.

#![forbid(unsafe_code)]

/// Port of `unreleased_tooltip` (`src/utils/release_gate.py:40`).
///
/// `is_dlc_app` defaults to `False` in the source.
pub fn unreleased_tooltip(item_id: String, is_dlc_app: bool) -> Result<String, String> {
    let what = if is_dlc_app { "DLC" } else { "Depot" };
    Ok(format!(
        "{what} {item_id} is not released on Steam (upcoming or unpublished).\nValve has not published its files or decryption keys, so it cannot be enabled yet."
    ))
}
