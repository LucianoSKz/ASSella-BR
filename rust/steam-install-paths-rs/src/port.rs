//! The Rust port of `src/utils/steam_install_paths.py`.
//!
//! Return `Err` where the source throws or raises: the caller gets an error there too.

#![forbid(unsafe_code)]

fn normpath(path: &str) -> String {
    if path.is_empty() {
        return ".".to_string();
    }
    let initial_slashes = if path.starts_with("//") && !path.starts_with("///") {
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
        format!("{}{joined}", "/".repeat(initial_slashes))
    } else if joined.is_empty() {
        ".".to_string()
    } else {
        joined
    }
}

fn basename_of_normpath(path: &str) -> String {
    normpath(path).rsplit('/').next().unwrap_or("").to_string()
}

/// Port of `describe_untracked_install` (`src/utils/steam_install_paths.py:118`).
///
/// `tracked_installdir` defaults to `None` in the source.
///
/// `tracked_path` defaults to `None` in the source.
pub fn describe_untracked_install(
    install_path: String,
    tracked_installdir: Option<String>,
    tracked_path: Option<String>,
) -> Result<String, String> {
    let folder = if install_path.is_empty() {
        "this folder".to_string()
    } else {
        basename_of_normpath(&install_path)
    };
    let tracked = tracked_path
        .filter(|value| !value.is_empty())
        .or(tracked_installdir.filter(|value| !value.is_empty()));
    if let Some(tracked) = tracked {
        return Ok(format!(
            "Steam tracks this game in \"{tracked}\", not in \"{folder}\". This folder is a duplicate or orphaned copy: Steam will not launch, update or verify it, and the copy it runs is the one in the tracked folder."
        ));
    }
    Ok(format!(
        "\"{folder}\" is a copy of this game that Steam does not track. Steam launches and updates the folder named by the game's appmanifest, so changes made here are not seen by Steam."
    ))
}

/// Port of `untracked_install_badge_tooltip` (`src/utils/steam_install_paths.py:148`).
///
/// `tracked_installdir` defaults to `None` in the source.
///
/// `tracked_path` defaults to `None` in the source.
pub fn untracked_install_badge_tooltip(
    install_path: String,
    tracked_installdir: Option<String>,
    tracked_path: Option<String>,
) -> Result<String, String> {
    let detail = describe_untracked_install(install_path, tracked_installdir, tracked_path)?;
    Ok(format!(
        "Duplicate install - open Game Details for the full explanation. {detail}"
    ))
}
