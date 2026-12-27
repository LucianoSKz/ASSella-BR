//! The Rust port of `_base64url` (`src/core/lua_tools_api.py:67`).
//!
//! Return `Err` where the source throws or raises: the caller gets an error there too.

#![forbid(unsafe_code)]

const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";

/// Port of `_base64url` (`src/core/lua_tools_api.py:67`).
pub fn _base64url(data: Vec<u8>) -> Result<String, String> {
    let mut out = String::with_capacity(data.len().div_ceil(3) * 4);
    for chunk in data.chunks(3) {
        let b0 = u32::from(chunk[0]);
        let b1 = chunk.get(1).map(|&b| u32::from(b)).unwrap_or(0);
        let b2 = chunk.get(2).map(|&b| u32::from(b)).unwrap_or(0);
        let group = (b0 << 16) | (b1 << 8) | b2;
        out.push(ALPHABET[((group >> 18) & 0x3f) as usize] as char);
        out.push(ALPHABET[((group >> 12) & 0x3f) as usize] as char);
        if chunk.len() > 1 {
            out.push(ALPHABET[((group >> 6) & 0x3f) as usize] as char);
        }
        if chunk.len() > 2 {
            out.push(ALPHABET[(group & 0x3f) as usize] as char);
        }
    }
    Ok(out)
}
