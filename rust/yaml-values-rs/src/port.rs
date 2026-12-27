//! The Rust port of `src/utils/yaml/yaml_values.py` (pure boolean rewrite).
//!
//! Return `Err` where the source throws or raises: the caller gets an error there too.

#![forbid(unsafe_code)]

use regex::Regex;
use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};

const TRUE_SPELLINGS: &[&str] = &["yes", "true", "on", "enabled", "1"];
const FALSE_SPELLINGS: &[&str] = &["no", "false", "off", "disabled", "0"];
const BOOL_SPELLINGS_SORTED: &[&str] = &[
    "disabled", "enabled", "false", "true", "yes", "off", "no", "on", "1", "0",
];

fn re(pattern: &str) -> Regex {
    // INFALLIBLE: fixed pattern with no user input.
    Regex::new(pattern).expect("fixed regex")
}

fn py_isspace(c: char) -> bool {
    c.is_whitespace() || ('\u{1c}'..='\u{1f}').contains(&c)
}

fn py_strip(text: &str) -> &str {
    text.trim_matches(py_isspace)
}

fn py_escape(text: &str) -> String {
    let mut out = String::new();
    for c in text.chars() {
        if "-./\\^$*+?()[]{}|".contains(c) {
            out.push('\\');
        } else if !c.is_ascii() {
            // Python 3.7+ re.escape only escapes ASCII punctuation/whitespace; leave Unicode raw.
        }
        out.push(c);
    }
    out
}

/// Python `re.IGNORECASE` simple case-fold equivalence for the spellings we care about:
/// matched value is mapped to lowercase inside the pattern via character classes.
fn fold_class(word: &str) -> String {
    let mut out = String::new();
    for c in word.chars() {
        let lc = c.to_lowercase().next().unwrap_or(c);
        match lc {
            's' => out.push_str("[sS\u{017f}]"),
            'i' => out.push_str("[iI\u{0131}]"),
            'k' => out.push_str("[kK\u{212a}]"),
            'f' => out.push_str("[fF]"),
            c => {
                let up = c.to_uppercase().next().unwrap_or(c);
                if up != c {
                    out.push('[');
                    out.push(c);
                    out.push(up);
                    out.push(']');
                } else {
                    out.push(c);
                }
            }
        }
    }
    out
}

/// Build a regex that is Python-case-insensitive for a literal key: each ASCII letter
/// becomes a class with its upper/lower variants; other chars are escaped.
fn py_icase_literal(text: &str) -> String {
    let mut out = String::new();
    for c in text.chars() {
        if c.is_ascii_alphabetic() {
            out.push('[');
            out.push(c.to_ascii_lowercase());
            out.push(c.to_ascii_uppercase());
            out.push(']');
        } else if "\\^$.|?*+()[]{}\"".contains(c) {
            out.push('\\');
            out.push(c);
        } else {
            out.push(c);
        }
    }
    out
}

fn spellings_alt() -> String {
    let parts: Vec<String> = BOOL_SPELLINGS_SORTED
        .iter()
        .map(|s| fold_class(s))
        .collect();
    format!("(?:{})", parts.join("|"))
}

struct BoolMatch {
    start: usize,
    end: usize,
    val: String,
}

fn bool_pattern(key: &str) -> Arc<Regex> {
    static CACHE: OnceLock<Mutex<HashMap<String, Arc<Regex>>>> = OnceLock::new();
    let cache = CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    if let Ok(guard) = cache.lock()
        && let Some(hit) = guard.get(key)
    {
        return Arc::clone(hit);
    }
    let pattern = format!(
        r#"(?m)^['"]?{}['"]?[ \t]*:[ \t]*(?P<quote>["']?)(?P<val>{})"#,
        py_icase_literal(key),
        spellings_alt()
    );
    let compiled = Arc::new(Regex::new(&pattern).expect("generated boolean pattern"));
    if let Ok(mut guard) = cache.lock() {
        guard.insert(key.to_string(), Arc::clone(&compiled));
    }
    compiled
}

fn tail_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| re(r#"\A(?:[ \t]*#[^\r\n]*|[ \t]*)\z"#))
}

fn comment_prefix_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| re(r"^[ \t]+#"))
}

fn find_bool_match(content: &str, pattern: &Regex) -> Option<BoolMatch> {
    for caps in pattern.captures_iter(content) {
        let whole = caps.get(0)?;
        let quote = caps.name("quote").map_or("", |g| g.as_str());
        let val = caps.name("val").map_or("", |g| g.as_str());
        let after_val = whole.end();
        let mut end = after_val;
        if !quote.is_empty() {
            if !content[after_val..].starts_with(quote) {
                continue;
            }
            end += quote.len();
        }
        let rest = &content[end..];
        let line_end = rest.find('\n').map_or(rest.len(), |p| {
            if p > 0 && rest.as_bytes()[p - 1] == b'\r' {
                p - 1
            } else {
                p
            }
        });
        let until_newline = &rest[..line_end];
        let until_newline = until_newline.trim_end_matches('\r');
        if !tail_re().is_match(until_newline) {
            continue;
        }
        return Some(BoolMatch {
            start: whole.start(),
            end,
            val: val.to_string(),
        });
    }
    None
}

fn key_line_pattern(key: &str) -> Arc<Regex> {
    static CACHE: OnceLock<Mutex<HashMap<String, Arc<Regex>>>> = OnceLock::new();
    let cache = CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    if let Ok(guard) = cache.lock()
        && let Some(hit) = guard.get(key)
    {
        return Arc::clone(hit);
    }
    let pattern = format!(
        r#"^(?P<key>['"]?{}['"]?[ \t]*:[ \t]*)(?:"(?:[^"\\\r\n]|\\.)*"|'(?:[^'\r\n]|'')*'|[^#\r\n]*?)?(?P<tail>[ \t]+#[^\r\n]*)?\r?(?:\n)?\z"#,
        py_escape(key)
    );
    let compiled = Arc::new(Regex::new(&pattern).expect("generated key line pattern"));
    if let Ok(mut guard) = cache.lock() {
        guard.insert(key.to_string(), Arc::clone(&compiled));
    }
    compiled
}

fn spellings_to_bool(value: &str) -> Option<bool> {
    let v = value.to_lowercase();
    let v = v
        .replace('ſ', "s")
        .replace('ı', "i")
        .replace('\u{212a}', "k");
    if TRUE_SPELLINGS.contains(&v.as_str()) {
        return Some(true);
    }
    if FALSE_SPELLINGS.contains(&v.as_str()) {
        return Some(false);
    }
    None
}

fn split_first_line(text: &str) -> &str {
    if let Some(pos) = text.find('\n') {
        let mut end = pos;
        if end > 0 && text.as_bytes()[end - 1] == b'\r' {
            end -= 1;
        }
        &text[..end]
    } else {
        text
    }
}

fn rewrite_key_line(content: &str, key: &str, new_value: &str) -> Option<String> {
    let pattern = key_line_pattern(key);
    let m = pattern.captures(content)?;
    let whole = m.get(0)?;
    let tail = m.name("tail").map_or("", |g| g.as_str());
    let key_part = m.name("key").map_or("", |g| g.as_str());
    let separator = if key_part.ends_with(' ') || key_part.ends_with('\t') {
        ""
    } else {
        " "
    };
    let tail = if tail.starts_with('\t') {
        format!(" {}", tail.trim_start_matches('\t'))
    } else {
        tail.to_string()
    };
    let replacement = format!("{key_part}{separator}{new_value}{tail}");
    let mut out = String::with_capacity(content.len());
    out.push_str(&content[..whole.start()]);
    out.push_str(&replacement);
    out.push_str(&content[whole.end()..]);
    Some(out)
}

fn append_key_line(content: &str, key: &str, new_value: &str) -> String {
    let head = content.trim_end_matches(['\r', '\n']);
    let newline = if content.contains("\r\n") {
        "\r\n"
    } else {
        "\n"
    };
    if head.is_empty() {
        return format!("{key}: {new_value}{newline}");
    }
    format!("{head}{newline}{newline}{key}: {new_value}{newline}")
}

static COMMENT_REST_RE: OnceLock<Regex> = OnceLock::new();

/// Port of `set_yaml_boolean_content` (`src/utils/yaml/yaml_values.py:151`).
pub fn set_yaml_boolean_content(
    content: String,
    key: String,
    value_key: bool,
) -> Result<Option<String>, String> {
    let new_value = if value_key { "yes" } else { "no" };
    let pattern = bool_pattern(&key);
    let matched = find_bool_match(&content, &pattern);

    if let Some(ref m) = matched {
        let end = m.end;
        let line_rest = split_first_line(&content[end..]);
        let line_rest_clean = line_rest.replace('\t', " ");
        let line_rest_stripped = py_strip(&line_rest_clean);
        if !line_rest_stripped.is_empty() && !comment_prefix_re().is_match(&line_rest_clean) {
            return Ok(None);
        }
    }

    if matched.is_none() {
        if let Some(new_content) = rewrite_key_line(&content, &key, new_value) {
            return Ok(Some(new_content));
        }
        return Ok(Some(append_key_line(&content, &key, new_value)));
    }

    let m = matched.unwrap();
    let val = m.val.as_str();
    if spellings_to_bool(val) == Some(value_key) {
        return Ok(None);
    }
    let line_start = m.start;
    let line_end = m.end;
    let after_value = split_first_line(&content[line_end..]);
    if !tail_re().is_match(after_value) {
        return Ok(None);
    }

    let matched_span = &content[line_start..line_end];
    let prefix_len = matched_span.len().saturating_sub(val.len());
    let prefix = &matched_span[..prefix_len];
    let rest = &content[line_end..];
    let comment_re = COMMENT_REST_RE.get_or_init(|| re(r"(?s)^([ \t]*)(#[^\r\n]*)?(\r?\n.*)?$"));
    let new_rest = if let Some(cm) = comment_re.captures(rest) {
        let sep = cm.get(1).map_or("", |g| g.as_str()).replace('\t', " ");
        let comment = cm.get(2).map_or("", |g| g.as_str());
        let remainder = cm.get(3).map_or("", |g| g.as_str());
        format!("{sep}{comment}{remainder}")
    } else {
        rest.to_string()
    };
    let mut out = String::with_capacity(content.len());
    out.push_str(&content[..line_start]);
    out.push_str(prefix);
    out.push_str(new_value);
    out.push_str(&new_rest);
    Ok(Some(out))
}
