//! The Rust port of `src/utils/single_instance.py` (`get_ipc_server_name`).
//!
//! Return `Err` where the source throws or raises: the caller gets an error there too.

#![forbid(unsafe_code)]

/// Port of `get_ipc_server_name` (`src/utils/single_instance.py:13`).
pub fn get_ipc_server_name() -> Result<String, String> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        let uid = std::env::var("HOME")
            .ok()
            .and_then(|home| std::fs::metadata(home).ok())
            .map(|m| m.uid().to_string())
            .unwrap_or_else(|| "win".to_string());
        Ok(format!("assella_desktop_ipc_{uid}"))
    }
    #[cfg(not(unix))]
    {
        Ok("assella_desktop_ipc_win".to_string())
    }
}
