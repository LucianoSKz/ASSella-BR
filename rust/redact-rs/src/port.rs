//! The Rust port of `utils/kuroko/redact.py`.
//!
//! Return `Err` where the source throws or raises: the caller gets an error there too.

#![forbid(unsafe_code)]

use regex::Regex;
use serde_json::Value;
use std::sync::LazyLock;

const MASK: &str = "***";
const PROXY_SCHEMES: [&str; 6] = ["http", "https", "socks5", "socks5h", "socks4", "socks4a"];
const PROXY_FLAGS: [&str; 4] = ["-x", "--proxy", "-proxy", "--proxies"];
const SENSITIVE_QUERY_KEYS: [&str; 19] = [
    "password",
    "passwd",
    "pwd",
    "pass",
    "token",
    "access_token",
    "refresh_token",
    "api_key",
    "apikey",
    "api-key",
    "key",
    "secret",
    "auth",
    "authorization",
    "credential",
    "credentials",
    "session",
    "session_id",
    "sid",
];

static USERINFO_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?P<scheme>[a-zA-Z][a-zA-Z0-9+.-]*://)(?P<userinfo>[^/@\s'"<>]+)@"#).unwrap()
});
static BARE_USERINFO_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"^(?P<userinfo>[^/@\s'"<>]+)@"#).unwrap());
static QUERY_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"(?P<query>[?&][^ \t\r\n'"<>\]\)]*)"#).unwrap());
static URL_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"[a-zA-Z][a-zA-Z0-9+.-]*://[^\s'"<>]+"#).unwrap());
static BARE_CRED_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r#"([A-Za-z0-9._~%+-]+):([^\n@'"<>]*?)@([A-Za-z0-9.-]+(?::\d+)?(?:[/?#][^\s'"<>\]\)]*)?)"#,
    )
    .unwrap()
});
static FLAG_SEP_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?P<flag>--proxy|-proxy|--proxies|-x)(?P<sep>=|\s+)(?P<value>[^\s'"<>]+)"#)
        .unwrap()
});
static FLAG_REPR_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?P<prefix>'(?:--proxy|-proxy|--proxies|-x)'\s*,\s*')(?P<value>[^']+)(?P<suffix>')",
    )
    .unwrap()
});
static FLAG_ATTACHED_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?P<flag>-x)(?P<value>[a-zA-Z][a-zA-Z0-9+.-]*://[^\s'"<>]+)"#).unwrap()
});

fn py_isspace(c: char) -> bool {
    c.is_whitespace() || ('\u{1c}'..='\u{1f}').contains(&c)
}

fn py_strip(text: &str) -> &str {
    text.trim_matches(py_isspace)
}

fn py_truthy(value: &Value) -> bool {
    match value {
        Value::Null => false,
        Value::Bool(flag) => *flag,
        Value::Number(number) => number.as_f64().is_some_and(|f| f != 0.0),
        Value::String(text) => !text.is_empty(),
        Value::Array(items) => !items.is_empty(),
        Value::Object(map) => !map.is_empty(),
    }
}

fn py_repr_string(text: &str) -> String {
    format!("'{}'", text.replace('\\', "\\\\").replace('\'', "\\'"))
}

fn py_str(value: &Value) -> String {
    match value {
        Value::Null => "None".to_string(),
        Value::Bool(flag) => (if *flag { "True" } else { "False" }).to_string(),
        Value::Number(number) => number.to_string(),
        Value::String(text) => text.clone(),
        Value::Array(items) => format!(
            "[{}]",
            items
                .iter()
                .map(py_repr_value)
                .collect::<Vec<_>>()
                .join(", ")
        ),
        Value::Object(map) => format!(
            "{{{}}}",
            map.iter()
                .map(|(k, v)| format!("'{}': {}", k, py_repr_value(v)))
                .collect::<Vec<_>>()
                .join(", ")
        ),
    }
}

fn py_repr_value(value: &Value) -> String {
    match value {
        Value::String(text) => py_repr_string(text),
        other => py_str(other),
    }
}

fn authority_of(text: &str) -> String {
    let mut rest = match text.split_once("://") {
        Some((_, rest)) => rest.to_string(),
        None => text.to_string(),
    };
    for sep in ['/', '?', '#'] {
        if let Some(cut) = rest.find(sep) {
            rest.truncate(cut);
        }
    }
    rest
}

fn aggressive_strip_authority(text: &str) -> String {
    if !text.contains('@') {
        return text.to_string();
    }
    if let Some((prefix, rest)) = text.split_once("://") {
        let mut slash = rest.len();
        for sep in ['/', '?', '#'] {
            if let Some(cut) = rest.find(sep)
                && cut < slash
            {
                slash = cut;
            }
        }
        let (authority, tail) = rest.split_at(slash);
        if let Some((_, after)) = authority.rsplit_once('@') {
            return format!("{prefix}://{after}{tail}");
        }
        return text.to_string();
    }
    let mut slash = text.len();
    for sep in ['/', '?', '#'] {
        if let Some(cut) = text.find(sep)
            && cut < slash
        {
            slash = cut;
        }
    }
    let (head, tail) = text.split_at(slash);
    if let Some((before, _)) = head.split_once('@')
        && before.contains(':')
    {
        let after = head.rsplit_once('@').map(|(_, a)| a).unwrap_or(head);
        return format!("{after}{tail}");
    }
    text.to_string()
}

fn userinfo_secret_parts(url: &str) -> Vec<String> {
    let mut parts: Vec<String> = Vec::new();
    let mut push = |value: &str| {
        if !value.is_empty() && !parts.iter().any(|p| p == value) {
            parts.push(value.to_string());
        }
    };
    for candidate in urlsplit_userinfo(url) {
        if !candidate.is_empty() {
            push(&candidate);
            let encoded = quote_percent(&candidate);
            if encoded != candidate {
                push(&encoded);
            }
        }
    }
    if let Some(caps) = USERINFO_RE.captures(url)
        && let Some(userinfo) = caps.name("userinfo")
    {
        push(userinfo.as_str());
    }
    let authority = authority_of(url);
    if let Some((userinfo, _)) = authority.rsplit_once('@') {
        push(userinfo);
        if let Some((user, password)) = userinfo.split_once(':') {
            push(user);
            push(password);
        }
    }
    parts
}

fn urlsplit_userinfo(url: &str) -> Vec<String> {
    let mut rest = url;
    if let Some((scheme, after)) = rest.split_once("://") {
        let valid = scheme
            .chars()
            .next()
            .is_some_and(|c| c.is_ascii_alphabetic())
            && scheme
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '.' | '-'));
        if !valid {
            return Vec::new();
        }
        rest = after;
    } else if let Some(after) = rest.strip_prefix("//") {
        rest = after;
    } else {
        return Vec::new();
    }
    let authority = rest.split(['/', '?', '#']).next().unwrap_or("");
    let Some((userinfo, _)) = authority.rsplit_once('@') else {
        return Vec::new();
    };
    match userinfo.split_once(':') {
        Some((user, password)) => vec![user.to_string(), password.to_string()],
        None => vec![userinfo.to_string()],
    }
}

fn quote_percent(text: &str) -> String {
    let mut out = String::new();
    for byte in text.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'.' | b'-' | b'~') {
            out.push(byte as char);
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

fn credential_remnant(text: &str) -> bool {
    let authority = authority_of(text);
    authority
        .rsplit_once('@')
        .is_some_and(|(before, _)| before.contains(':'))
}

fn parse_qsl(query: &str) -> Vec<(String, String)> {
    if query.is_empty() {
        return Vec::new();
    }
    query
        .split('&')
        .filter(|pair| !pair.is_empty())
        .map(|pair| {
            let (key, value) = pair.split_once('=').unwrap_or((pair, ""));
            (percent_decode(key), percent_decode(value))
        })
        .filter(|(k, _)| !k.is_empty())
        .collect()
}

fn percent_decode(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out: Vec<u8> = Vec::new();
    let mut idx = 0;
    while idx < bytes.len() {
        match bytes[idx] {
            b'+' => {
                out.push(b' ');
                idx += 1;
            }
            b'%' if idx + 2 < bytes.len() => {
                let hex = &text[idx + 1..idx + 3];
                if let Ok(byte) = u8::from_str_radix(hex, 16) {
                    out.push(byte);
                    idx += 3;
                } else {
                    out.push(b'%');
                    idx += 1;
                }
            }
            byte => {
                out.push(byte);
                idx += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn redact_query_string(query: &str) -> String {
    if query.is_empty() {
        return query.to_string();
    }
    let pairs = parse_qsl(query);
    if pairs.is_empty() {
        return query.to_string();
    }
    let mut out = Vec::new();
    for (key, value) in pairs {
        if SENSITIVE_QUERY_KEYS.contains(&key.to_lowercase().as_str()) {
            out.push(format!("{key}={MASK}"));
        } else if value.is_empty() {
            out.push(key);
        } else {
            out.push(format!("{key}={}", quote_percent(&value)));
        }
    }
    out.join("&")
}

fn scheme_present(text: &str) -> Option<(String, String)> {
    let (scheme, rest) = text.split_once("://")?;
    let valid = scheme
        .chars()
        .next()
        .is_some_and(|c| c.is_ascii_alphabetic())
        && scheme
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '.' | '-'));
    if valid {
        Some((scheme.to_string(), rest.to_string()))
    } else {
        None
    }
}

/// Parsed pieces of a Python `urllib.parse.urlsplit`: scheme, netloc, path.
fn urlsplit(text: &str) -> Result<(String, String, String), String> {
    let trimmed: String = text
        .trim_start_matches(|c: char| c as u32 <= 0x20)
        .chars()
        .map(|c| {
            if matches!(c, '\t' | '\r' | '\n') {
                ' '
            } else {
                c
            }
        })
        .collect();
    let mut rest = trimmed;
    let mut scheme = String::new();
    let mut has_authority = false;
    if let Some((found_scheme, after)) = scheme_present(&rest) {
        scheme = found_scheme.to_lowercase();
        rest = after;
        has_authority = true;
    } else if rest.starts_with("//") {
        rest = rest[2..].to_string();
        has_authority = true;
    }
    let mut netloc = String::new();
    if has_authority {
        let delim = rest.find(['/', '?', '#']).unwrap_or(rest.len());
        netloc = rest[..delim].to_string();
        rest = rest[delim..].to_string();
    }
    if let Some(idx) = rest.find('?') {
        rest.truncate(idx);
    }
    if let Some(idx) = rest.find('#') {
        rest.truncate(idx);
    }
    if netloc.contains('[') != netloc.contains(']') {
        return Err("Invalid IPv6 URL".to_string());
    }
    if netloc.contains('[') && netloc.contains(']') {
        let hostport = netloc.rsplit_once('@').map(|(_, h)| h).unwrap_or(&netloc);
        let (before, bracketed) = hostport.split_once('[').unwrap_or(("", ""));
        if !before.is_empty() {
            return Err("Invalid IPv6 URL".to_string());
        }
        let Some((host, after)) = bracketed.split_once(']') else {
            return Err("Invalid IPv6 URL".to_string());
        };
        if !after.is_empty() && !after.starts_with(':') {
            return Err("Invalid IPv6 URL".to_string());
        }
        let valid_v6 = host.parse::<std::net::Ipv6Addr>().is_ok();
        let valid_v4 = host.parse::<std::net::Ipv4Addr>().is_ok();
        let valid_future = host.starts_with(['v', 'V'])
            && host[1..].split_once('.').is_some_and(|(hex, tail)| {
                !hex.is_empty() && hex.chars().all(|c| c.is_ascii_hexdigit()) && !tail.is_empty()
            });
        if valid_v4 || (!valid_v6 && !valid_future) {
            return Err("Invalid IPv6 URL".to_string());
        }
    }
    Ok((scheme, netloc, rest))
}

fn split_hostport(netloc: &str) -> Option<(String, Option<String>, Option<String>)> {
    let hostport = netloc.rsplit_once('@').map(|(_, h)| h).unwrap_or(netloc);
    let (host, port) = if let Some(open) = hostport.find('[') {
        let bracketed = &hostport[open + 1..];
        let close = bracketed.find(']')?;
        let host = bracketed[..close].to_string();
        let after = &bracketed[close + 1..];
        let port = after.split_once(':').map(|(_, port)| port).unwrap_or("");
        let port = if port.is_empty() {
            None
        } else {
            Some(port.to_string())
        };
        (host, port)
    } else {
        match hostport.split_once(':') {
            Some((host, port)) => (
                host.to_string(),
                if port.is_empty() {
                    None
                } else {
                    Some(port.to_string())
                },
            ),
            None => (hostport.to_string(), None),
        }
    };
    Some((host, port, None))
}

fn lower_hostname(host: &str) -> String {
    match host.split_once('%') {
        Some((before, zone)) => format!("{}%{zone}", before.to_lowercase()),
        None => host.to_lowercase(),
    }
}

fn redact_url_impl(url: &Value) -> String {
    if matches!(url, Value::Null) {
        return String::new();
    }
    let raw = py_strip(&py_str(url)).to_string();
    if raw.is_empty() {
        return String::new();
    }
    let (scheme, netloc, path) = match urlsplit(&raw) {
        Ok(parsed) => parsed,
        Err(_) => {
            let mut text = raw.split('?').next().unwrap_or(&raw).to_string();
            text = text.split('#').next().unwrap_or(&text).to_string();
            text = aggressive_strip_authority(&text);
            text = USERINFO_RE.replace_all(&text, "${scheme}").into_owned();
            text = aggressive_strip_authority(&text);
            if credential_remnant(&text) {
                return MASK.to_string();
            }
            if !text.contains("://") && !text.contains('@') {
                let head = text.split('/').next().unwrap_or(&text);
                if let Some((_, pw)) = head.split_once(':')
                    && !pw.is_empty()
                    && !pw.chars().all(|c| c.is_ascii_digit())
                {
                    return MASK.to_string();
                }
            }
            return text;
        }
    };
    if !netloc.is_empty() {
        let hostport = netloc.rsplit_once('@').map(|(_, h)| h).unwrap_or(&netloc);
        let mut host = if let Some(open) = hostport.find('[') {
            let bracketed = &hostport[open + 1..];
            bracketed[..bracketed.find(']').unwrap_or(0)].to_string()
        } else {
            hostport
                .split_once(':')
                .map(|(h, _)| h)
                .unwrap_or(hostport)
                .to_string()
        };
        host = lower_hostname(&host);
        if host.contains(':') && !host.starts_with('[') {
            host = format!("[{host}]");
        }
        let raw_port = split_hostport(&netloc).and_then(|(_, p, _)| p);
        let port = match raw_port {
            None => None,
            Some(port) if port.chars().all(|c| c.is_ascii_digit()) => port
                .parse::<u64>()
                .ok()
                .filter(|&n| n <= 65535)
                .map(|n| n as u16),
            Some(_) => {
                let seg = if hostport.starts_with('[') {
                    hostport
                        .split_once(']')
                        .and_then(|(_, after)| after.split_once(':'))
                        .map(|(_, p)| p)
                        .unwrap_or("")
                } else {
                    hostport.split_once(':').map(|(_, p)| p).unwrap_or("")
                };
                let digits: String = seg.chars().take_while(|c| c.is_ascii_digit()).collect();
                digits
                    .parse::<u64>()
                    .ok()
                    .filter(|&n| n <= 65535)
                    .map(|n| n as u16)
            }
        };
        let netloc = match port {
            Some(port) => format!("{host}:{port}"),
            None => host,
        };
        let mut rebuilt = if netloc.is_empty() {
            path
        } else if path.is_empty() || path.starts_with('/') {
            format!("//{netloc}{path}")
        } else {
            format!("//{netloc}/{path}")
        };
        if !scheme.is_empty() {
            rebuilt = format!("{scheme}:{rebuilt}");
        }
        return rebuilt;
    }
    let mut text = raw.split('?').next().unwrap_or(&raw).to_string();
    text = text.split('#').next().unwrap_or(&text).to_string();
    text = aggressive_strip_authority(&text);
    text = USERINFO_RE.replace_all(&text, "${scheme}").into_owned();
    text = aggressive_strip_authority(&text);
    if credential_remnant(&text) {
        return MASK.to_string();
    }
    if !text.contains("://") && !text.contains('@') {
        let head = text.split('/').next().unwrap_or(&text);
        if let Some((_, pw)) = head.split_once(':')
            && !pw.is_empty()
            && !pw.chars().all(|c| c.is_ascii_digit())
        {
            return MASK.to_string();
        }
    }
    text
}

fn erase_proxy_value(value: &Value) -> String {
    let raw = py_str(value);
    let cleaned = redact_url_impl(&Value::String(raw.clone()));
    for secret in userinfo_secret_parts(&raw) {
        if secret.chars().count() >= 2 && cleaned.contains(&secret) {
            return MASK.to_string();
        }
    }
    if credential_remnant(&cleaned) {
        return MASK.to_string();
    }
    cleaned
}

/// Port of `redact_proxy_url` (`utils/kuroko/redact.py:198`).
pub fn redact_proxy_url(url: Value) -> Result<String, String> {
    Ok(redact_url_impl(&url))
}

fn normalize_route(
    proxy_url: Option<Value>,
    require_proxy: bool,
    what: &str,
) -> Result<Option<String>, String> {
    let Some(url) = proxy_url else {
        if require_proxy {
            return Err(format!(
                "RuntimeError: Refusing unproxied {what}: require_proxy is set but no explicit proxy_url was supplied (no direct network access attempted)."
            ));
        }
        return Ok(None);
    };
    let raw = py_str(&url);
    let stripped = py_strip(&raw).to_string();
    if stripped.is_empty() {
        if require_proxy {
            return Err(format!(
                "RuntimeError: Refusing unproxied {what}: require_proxy is set but the explicit proxy_url is blank (no direct network access attempted)."
            ));
        }
        if !raw.is_empty() {
            return Err(format!(
                "ValueError: Malformed proxy_url for {what}: whitespace-only route; supply a valid proxy URL or omit proxy_url entirely."
            ));
        }
        return Ok(None);
    }
    if stripped
        .chars()
        .any(|c| c.is_whitespace() || (c as u32) < 32 || c as u32 == 127)
    {
        return Err(format!(
            "ValueError: Malformed proxy_url for {what}: whitespace/control characters are not allowed in a proxy route."
        ));
    }
    let mut normalized = if stripped.contains("://") {
        stripped.clone()
    } else {
        format!("socks5h://{stripped}")
    };
    let low = normalized.to_lowercase();
    if low.starts_with("socks5://") {
        normalized = format!("socks5h://{}", &normalized["socks5://".len()..]);
    } else if low.starts_with("socks4://") {
        normalized = format!("socks4a://{}", &normalized["socks4://".len()..]);
    }
    let (scheme, netloc, _) = match urlsplit(&normalized) {
        Ok(parsed) => parsed,
        Err(_) => {
            return Err(format!(
                "ValueError: Malformed proxy_url for {what}: unparseable URL."
            ));
        }
    };
    if !PROXY_SCHEMES.contains(&scheme.as_str()) {
        return Err(format!(
            "ValueError: Malformed proxy_url for {what}: unsupported scheme (expected http/https/socks5/socks5h/socks4/socks4a)."
        ));
    }
    let Some((host, port, _)) = split_hostport(&netloc) else {
        return Err(format!(
            "ValueError: Malformed proxy_url for {what}: missing host."
        ));
    };
    if host.is_empty() {
        return Err(format!(
            "ValueError: Malformed proxy_url for {what}: missing host."
        ));
    }
    if let Some(port) = port
        && (!port.chars().all(|c| c.is_ascii_digit())
            || port.parse::<u64>().map_or(true, |n| n > 65535))
    {
        return Err(format!(
            "ValueError: Malformed proxy_url for {what}: invalid port."
        ));
    }
    Ok(Some(normalized))
}

/// Port of `normalize_proxy_route` (`utils/kuroko/redact.py:266`).
pub fn normalize_proxy_route(
    proxy_url: Option<Value>,
    require_proxy: bool,
    what: String,
) -> Result<Option<String>, String> {
    normalize_route(proxy_url, require_proxy, &what)
}

fn replace_with_guard<F>(text: &str, re: &Regex, mut build: F) -> String
where
    F: FnMut(&regex::Captures, usize) -> Option<String>,
{
    let mut out = String::new();
    let mut last = 0;
    for caps in re.captures_iter(text) {
        if let Some(whole) = caps.get(0) {
            let replacement = build(&caps, whole.start());
            out.push_str(&text[last..whole.start()]);
            match replacement {
                Some(replacement) => out.push_str(&replacement),
                None => out.push_str(whole.as_str()),
            }
            last = whole.end();
        }
    }
    out.push_str(&text[last..]);
    out
}

fn redact_text(text: &Value, proxy_url: Option<&Value>) -> String {
    if matches!(text, Value::Null) {
        return String::new();
    }
    let mut rendered = py_str(text);
    if rendered.is_empty() {
        return rendered;
    }
    if let Some(proxy) = proxy_url
        && py_truthy(proxy)
    {
        let raw_url = py_strip(&py_str(proxy)).to_string();
        if !raw_url.is_empty() {
            rendered =
                rendered.replace(&raw_url, &redact_url_impl(&Value::String(raw_url.clone())));
            for secret in userinfo_secret_parts(&raw_url) {
                rendered = rendered.replace(&secret, MASK);
            }
        }
    }
    rendered = FLAG_SEP_RE
        .replace_all(&rendered, |caps: &regex::Captures| {
            format!(
                "{}{}{}",
                &caps["flag"],
                &caps["sep"],
                erase_proxy_value(&Value::String(caps["value"].to_string()))
            )
        })
        .into_owned();
    rendered = FLAG_REPR_RE
        .replace_all(&rendered, |caps: &regex::Captures| {
            format!(
                "{}{}{}",
                &caps["prefix"],
                erase_proxy_value(&Value::String(caps["value"].to_string())),
                &caps["suffix"]
            )
        })
        .into_owned();
    rendered = replace_with_guard(&rendered, &FLAG_ATTACHED_RE, |caps, start| {
        if let Some(prev) = rendered[..start].chars().next_back()
            && (prev.is_alphanumeric() || matches!(prev, '/' | '-'))
        {
            return None;
        }
        Some(format!(
            "{}{}",
            &caps["flag"],
            erase_proxy_value(&Value::String(caps["value"].to_string()))
        ))
    });
    rendered = USERINFO_RE.replace_all(&rendered, "${scheme}").into_owned();
    rendered = replace_with_guard(&rendered, &BARE_CRED_RE, |caps, start| {
        if let Some(prev) = rendered[..start].chars().next_back()
            && (prev.is_alphanumeric() || matches!(prev, '.' | '/' | '@' | ':' | '-' | '_'))
        {
            return None;
        }
        Some(caps[3].to_string())
    });
    rendered = URL_RE
        .replace_all(&rendered, |caps: &regex::Captures| {
            redact_url_impl(&Value::String(caps[0].to_string()))
        })
        .into_owned();
    rendered = QUERY_RE
        .replace_all(&rendered, |caps: &regex::Captures| {
            let chunk = &caps["query"];
            let prefix = &chunk[..1];
            let rest = &chunk[1..];
            let (query, frag) = match rest.split_once('#') {
                Some((q, f)) => (q.to_string(), format!("#{f}")),
                None => (rest.to_string(), String::new()),
            };
            format!("{prefix}{}{frag}", redact_query_string(&query))
        })
        .into_owned();
    rendered
}

/// Port of `redact_proxy_text` (`utils/kuroko/redact.py:353`).
pub fn redact_proxy_text(text: Value, proxy_url: Option<Value>) -> Result<String, String> {
    Ok(redact_text(&text, proxy_url.as_ref()))
}

fn redact_argv(argv: Option<Vec<Value>>, proxy_url: Option<&Value>) -> Result<Vec<String>, String> {
    let Some(argv) = argv else {
        return Ok(Vec::new());
    };
    if argv.is_empty() {
        return Ok(Vec::new());
    }
    let items: Vec<String> = argv.iter().map(py_str).collect();
    let mut out = Vec::new();
    let mut idx = 0;
    while idx < items.len() {
        let token = &items[idx];
        if PROXY_FLAGS.contains(&token.as_str()) && idx + 1 < items.len() {
            out.push(token.clone());
            out.push(erase_proxy_value(&Value::String(items[idx + 1].clone())));
            idx += 2;
            continue;
        }
        let attached: Option<(String, String)> = if let Some(flag) =
            ["--proxy=", "-proxy=", "--proxies="]
                .iter()
                .find(|flag| token.starts_with(**flag))
        {
            Some((flag.to_string(), token[flag.len()..].to_string()))
        } else if token.starts_with("-x")
            && token.len() > 2
            && (token[2..].contains("://") || token[2..].contains('@'))
        {
            Some(("-x".to_string(), token[2..].to_string()))
        } else {
            None
        };
        if let Some((flag, value)) = attached {
            out.push(format!(
                "{flag}{}",
                erase_proxy_value(&Value::String(value))
            ));
            idx += 1;
            continue;
        }
        out.push(redact_text(&Value::String(token.clone()), proxy_url));
        idx += 1;
    }
    Ok(out)
}

/// Port of `redact_proxy_argv` (`utils/kuroko/redact.py:412`).
pub fn redact_proxy_argv(
    argv: Option<Value>,
    proxy_url: Option<Value>,
) -> Result<Vec<String>, String> {
    if argv.as_ref().is_none_or(|value| !py_truthy(value)) {
        return Ok(Vec::new());
    }
    let items: Option<Vec<Value>> = match argv {
        Some(Value::Array(items)) => Some(items),
        Some(Value::Object(map)) => Some(
            map.keys()
                .map(|key| Value::String(key.clone()))
                .collect::<Vec<_>>(),
        ),
        Some(Value::String(text)) => Some(
            text.chars()
                .map(|c| Value::String(c.to_string()))
                .collect::<Vec<_>>(),
        ),
        Some(Value::Bool(true)) => {
            return Err("TypeError: 'bool' object is not iterable".to_string());
        }
        Some(_) => return Err("TypeError: unsupported argument type".to_string()),
        None => None,
    };
    redact_argv(items, proxy_url.as_ref())
}
