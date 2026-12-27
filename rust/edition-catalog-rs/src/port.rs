//! The Rust port of `src/utils/edition_catalog.py`.
//!
//! Return `Err` where the source throws or raises: the caller gets an error there too.

#![forbid(unsafe_code)]

use regex::Regex;
use std::sync::OnceLock;

fn currency_regexes() -> &'static [Regex; 3] {
    static RES: OnceLock<[Regex; 3]> = OnceLock::new();
    RES.get_or_init(|| {
        let generic = r"(?:CP|Points?|Coins?|Credits?|Gems?|Tokens?|Plat(?:inum)?|Silver|Gold|Diamonds?|Atoms?|Crystals?|Cash)";
        let branded = r"\b(?:COD\s*Points|V-?Bucks|Minecoins?|Shark\s*Cash|Bloodpoints?|Auric\s*Cells?|Apex\s*Coins?)\b";
        let numbered = format!(
            r"(?:^|\b)\d[\d,. ]*\+?\s*(?:bonus\s+)?{generic}\b|\b{generic}\s*[x×]?\s*\d[\d,.]*\s*$"
        );
        let group = r"\b(?:points?|coins?|currency|virtual[\s_-]*currency|vc|tokens?|credits?|gems?|v-?bucks?|minecoins?)\b";
        [
            // INFALLIBLE: fixed regex with no user input.
            Regex::new(&format!("(?i){branded}")).expect("branded regex"),
            // INFALLIBLE: fixed regex with no user input.
            Regex::new(&format!("(?i){numbered}")).expect("numbered regex"),
            // INFALLIBLE: fixed regex with no user input.
            Regex::new(&format!("(?i){group}")).expect("group regex"),
        ]
    })
}

/// Port of `is_currency_option` (`src/utils/edition_catalog.py:250`).
pub fn is_currency_option(package_group: String, option_text: String) -> Result<bool, String> {
    let res = currency_regexes();
    if !package_group.is_empty() && res[2].is_match(&package_group) {
        return Ok(true);
    }
    Ok(res[0].is_match(&option_text) || res[1].is_match(&option_text))
}
