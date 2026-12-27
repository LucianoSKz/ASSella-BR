//! The Rust port of `src/utils/store_patch.py` (`blockers`).
//!
//! Return `Err` where the source throws or raises: the caller gets an error there too.

#![forbid(unsafe_code)]

/// Port of `blockers` (`src/utils/store_patch.py:210`).
pub fn blockers(
    at0m_enabled: bool,
    config_path: Option<std::path::PathBuf>,
) -> Result<Vec<String>, String> {
    let mut reasons: Vec<String> = Vec::new();
    if !at0m_enabled {
        reasons
            .push("Enable the at0-m engine on this tab first — the button feeds it.".to_string());
    }
    if let Some(path) = &config_path
        && !path.exists()
    {
        reasons.push(
            "SLSsteam's config.yaml was not found, so there is nothing to write to.".to_string(),
        );
    }
    Ok(reasons)
}
