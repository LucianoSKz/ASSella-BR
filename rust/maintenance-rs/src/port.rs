//! The Rust port of `src/utils/yaml/maintenance.py` (bypass LaunchOptions helpers).
//!
//! Return `Err` where the source throws or raises: the caller gets an error there too.

#![forbid(unsafe_code)]

use regex::Regex;
use std::sync::OnceLock;

const BYPASS_MARK: &str = "#assella-bypass";

fn py_isspace(c: char) -> bool {
    c.is_whitespace() || ('\u{1c}'..='\u{1f}').contains(&c)
}

fn py_strip(text: &str) -> &str {
    text.trim_matches(py_isspace)
}

fn re(pattern: &str) -> Regex {
    // INFALLIBLE: fixed pattern with no user input.
    Regex::new(pattern).expect("fixed regex")
}

fn dq_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| re(r#"([\\"$`])"#))
}

fn unquote_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| re(r"\\(.)"))
}

fn root_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| re(r#""\$root/((?:[^"\\]|\\.)*)""#))
}

fn legacy_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| re(r#"cmd\[-1\]=\\?["']?\$PWD/([^";'\n\\]+)"#))
}

fn bash_dq(text: &str) -> String {
    dq_re()
        .replace_all(text, |caps: &regex::Captures| format!("\\{}", &caps[1]))
        .into_owned()
}

fn bash_sq(text: &str) -> String {
    text.replace('\'', "'\\''")
}

fn yaml_unquote(value: &str) -> String {
    let v = py_strip(value);
    let chars: Vec<char> = v.chars().collect();
    if chars.len() >= 2 && chars[0] == chars[chars.len() - 1] {
        if chars[0] == '"' {
            let inner: String = chars[1..chars.len() - 1].iter().collect();
            return unquote_re()
                .replace_all(&inner, |caps: &regex::Captures| caps[1].to_string())
                .into_owned();
        }
        if chars[0] == '\'' {
            let inner: String = chars[1..chars.len() - 1].iter().collect();
            return inner.replace("''", "'");
        }
    }
    v.to_string()
}

/// Port of `build_bypass_launch_command` (`src/utils/yaml/maintenance.py:384`).
pub fn build_bypass_launch_command(relative_exe_path: String) -> Result<String, String> {
    let rel = py_strip(&relative_exe_path.replace('\\', "/"))
        .trim_start_matches('/')
        .to_string();
    let script = format!(
        "g=\"${{@: -1}}\"; r=\"${{g#*/steamapps/common/}}\"; \
         if [ \"$r\" != \"$g\" ]; then root=\"${{g%%/steamapps/common/*}}/steamapps/common/${{r%%/*}}\"; \
         else root=\"$PWD\"; fi; \
         set -- \"${{@:1:$#-1}}\" \"$root/{}\"; exec \"$@\" {BYPASS_MARK}",
        bash_dq(&rel)
    );
    let raw = format!("bash -c '{}' -- %command%", bash_sq(&script));
    Ok(format!(
        "\"{}\"",
        raw.replace('\\', "\\\\").replace('"', "\\\"")
    ))
}

/// Port of `extract_bypass_exe` (`src/utils/yaml/maintenance.py:416`).
pub fn extract_bypass_exe(launch_option_str: Option<String>) -> Result<Option<String>, String> {
    let Some(raw) = launch_option_str else {
        return Ok(None);
    };
    if raw.is_empty() {
        return Ok(None);
    }
    let plain = yaml_unquote(&raw);
    if plain.contains(BYPASS_MARK) {
        let script = plain.replace("'\\''", "'");
        if let Some(caps) = root_re().captures(&script)
            && let Some(m) = caps.get(1)
        {
            let unescaped = unquote_re()
                .replace_all(m.as_str(), |c: &regex::Captures| c[1].to_string())
                .into_owned();
            let trimmed = py_strip(&unescaped);
            return Ok(if trimmed.is_empty() {
                None
            } else {
                Some(trimmed.to_string())
            });
        }
        return Ok(None);
    }
    if let Some(caps) = legacy_re().captures(&raw)
        && let Some(m) = caps.get(1)
    {
        let trimmed = py_strip(m.as_str());
        if !trimmed.is_empty() {
            return Ok(Some(trimmed.to_string()));
        }
    }
    Ok(None)
}

/// Port of `is_legacy_bypass` (`src/utils/yaml/maintenance.py:436`).
pub fn is_legacy_bypass(launch_option_str: Option<String>) -> Result<bool, String> {
    let Some(raw) = launch_option_str else {
        return Ok(false);
    };
    if raw.is_empty() {
        return Ok(false);
    }
    let plain = yaml_unquote(&raw);
    if plain.contains(BYPASS_MARK) {
        return Ok(false);
    }
    Ok(extract_bypass_exe(Some(raw))?.is_some())
}
