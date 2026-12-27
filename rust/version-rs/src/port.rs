//! The Rust port of `src/utils/version.py`.

#![forbid(unsafe_code)]

use regex::Regex;
use serde_json::{Value, json};
use std::sync::OnceLock;

const R2_RELEASES_PUBLIC_URL: &str = "https://pub-16d0a0f940ee42f89e73b896a22be434.r2.dev";

const DECIMAL_RANGES: &[(u32, u32)] = &[
    (48, 57),
    (1632, 1641),
    (1776, 1785),
    (1984, 1993),
    (2406, 2415),
    (2534, 2543),
    (2662, 2671),
    (2790, 2799),
    (2918, 2927),
    (3046, 3055),
    (3174, 3183),
    (3302, 3311),
    (3430, 3439),
    (3558, 3567),
    (3664, 3673),
    (3792, 3801),
    (3872, 3881),
    (4160, 4169),
    (4240, 4249),
    (6112, 6121),
    (6160, 6169),
    (6470, 6479),
    (6608, 6617),
    (6784, 6793),
    (6800, 6809),
    (6992, 7001),
    (7088, 7097),
    (7232, 7241),
    (7248, 7257),
    (42528, 42537),
    (43216, 43225),
    (43264, 43273),
    (43472, 43481),
    (43504, 43513),
    (43600, 43609),
    (44016, 44025),
    (65296, 65305),
    (66720, 66729),
    (68912, 68921),
    (68928, 68937),
    (69734, 69743),
    (69872, 69881),
    (69942, 69951),
    (70096, 70105),
    (70384, 70393),
    (70736, 70745),
    (70864, 70873),
    (71248, 71257),
    (71360, 71369),
    (71376, 71395),
    (71472, 71481),
    (71904, 71913),
    (72016, 72025),
    (72688, 72697),
    (72784, 72793),
    (73040, 73049),
    (73120, 73129),
    (73552, 73561),
    (90416, 90425),
    (92768, 92777),
    (92864, 92873),
    (93008, 93017),
    (93552, 93561),
    (118000, 118009),
    (120782, 120831),
    (123200, 123209),
    (123632, 123641),
    (124144, 124153),
    (124401, 124410),
    (125264, 125273),
    (130032, 130041),
];

const DIGIT_RANGES: &[(u32, u32)] = &[
    (48, 57),
    (178, 179),
    (185, 185),
    (1632, 1641),
    (1776, 1785),
    (1984, 1993),
    (2406, 2415),
    (2534, 2543),
    (2662, 2671),
    (2790, 2799),
    (2918, 2927),
    (3046, 3055),
    (3174, 3183),
    (3302, 3311),
    (3430, 3439),
    (3558, 3567),
    (3664, 3673),
    (3792, 3801),
    (3872, 3881),
    (4160, 4169),
    (4240, 4249),
    (4969, 4977),
    (6112, 6121),
    (6160, 6169),
    (6470, 6479),
    (6608, 6618),
    (6784, 6793),
    (6800, 6809),
    (6992, 7001),
    (7088, 7097),
    (7232, 7241),
    (7248, 7257),
    (8304, 8304),
    (8308, 8313),
    (8320, 8329),
    (9312, 9320),
    (9332, 9340),
    (9352, 9360),
    (9450, 9450),
    (9461, 9469),
    (9471, 9471),
    (10102, 10110),
    (10112, 10120),
    (10122, 10130),
    (42528, 42537),
    (43216, 43225),
    (43264, 43273),
    (43472, 43481),
    (43504, 43513),
    (43600, 43609),
    (44016, 44025),
    (65296, 65305),
    (66720, 66729),
    (68160, 68163),
    (68912, 68921),
    (68928, 68937),
    (69216, 69224),
    (69714, 69722),
    (69734, 69743),
    (69872, 69881),
    (69942, 69951),
    (70096, 70105),
    (70384, 70393),
    (70736, 70745),
    (70864, 70873),
    (71248, 71257),
    (71360, 71369),
    (71376, 71395),
    (71472, 71481),
    (71904, 71913),
    (72016, 72025),
    (72688, 72697),
    (72784, 72793),
    (73040, 73049),
    (73120, 73129),
    (73552, 73561),
    (90416, 90425),
    (92768, 92777),
    (92864, 92873),
    (93008, 93017),
    (93552, 93561),
    (118000, 118009),
    (120782, 120831),
    (123200, 123209),
    (123632, 123641),
    (124144, 124153),
    (124401, 124410),
    (125264, 125273),
    (127232, 127242),
    (130032, 130041),
];

fn decimal_digit(c: char) -> Option<u8> {
    let code = c as u32;
    for &(start, end) in DECIMAL_RANGES {
        if (start..=end).contains(&code) {
            return Some((code - start) as u8);
        }
    }
    None
}

fn is_py_digit_char(c: char) -> bool {
    let code = c as u32;
    DIGIT_RANGES
        .iter()
        .any(|&(start, end)| (start..=end).contains(&code))
}

fn py_isdigit(text: &str) -> bool {
    !text.is_empty() && text.chars().all(is_py_digit_char)
}

fn py_isspace(c: char) -> bool {
    c.is_whitespace() || ('\u{1c}'..='\u{1f}').contains(&c)
}

fn py_strip(text: &str) -> &str {
    text.trim_matches(py_isspace)
}

const CASED_RANGES: &[(u32, u32)] = &[
    (0x41, 0x5A),
    (0x61, 0x7A),
    (0xAA, 0xAA),
    (0xB5, 0xB5),
    (0xBA, 0xBA),
    (0xC0, 0xD6),
    (0xD8, 0xF6),
    (0xF8, 0x1BA),
    (0x1BC, 0x1BF),
    (0x1C4, 0x293),
    (0x295, 0x2AF),
    (0x370, 0x373),
    (0x376, 0x377),
    (0x37B, 0x37D),
    (0x37F, 0x37F),
    (0x386, 0x386),
    (0x388, 0x38A),
    (0x38C, 0x38C),
    (0x38E, 0x3A1),
    (0x3A3, 0x3F5),
    (0x3F7, 0x481),
    (0x48A, 0x52F),
    (0x531, 0x556),
    (0x560, 0x588),
    (0x10A0, 0x10C5),
    (0x10C7, 0x10C7),
    (0x10CD, 0x10CD),
    (0x10D0, 0x10FA),
    (0x10FD, 0x10FF),
    (0x13A0, 0x13F5),
    (0x13F8, 0x13FD),
    (0x1C80, 0x1C8A),
    (0x1C90, 0x1CBA),
    (0x1CBD, 0x1CBF),
    (0x1D00, 0x1D2B),
    (0x1D6B, 0x1D77),
    (0x1D79, 0x1D9A),
    (0x1E00, 0x1F15),
    (0x1F18, 0x1F1D),
    (0x1F20, 0x1F45),
    (0x1F48, 0x1F4D),
    (0x1F50, 0x1F57),
    (0x1F59, 0x1F59),
    (0x1F5B, 0x1F5B),
    (0x1F5D, 0x1F5D),
    (0x1F5F, 0x1F7D),
    (0x1F80, 0x1FB4),
    (0x1FB6, 0x1FBC),
    (0x1FBE, 0x1FBE),
    (0x1FC2, 0x1FC4),
    (0x1FC6, 0x1FCC),
    (0x1FD0, 0x1FD3),
    (0x1FD6, 0x1FDB),
    (0x1FE0, 0x1FEC),
    (0x1FF2, 0x1FF4),
    (0x1FF6, 0x1FFC),
    (0x2102, 0x2102),
    (0x2107, 0x2107),
    (0x210A, 0x2113),
    (0x2115, 0x2115),
    (0x2119, 0x211D),
    (0x2124, 0x2124),
    (0x2126, 0x2126),
    (0x2128, 0x2128),
    (0x212A, 0x212D),
    (0x212F, 0x2134),
    (0x2139, 0x2139),
    (0x213C, 0x213F),
    (0x2145, 0x2149),
    (0x214E, 0x214E),
    (0x2160, 0x217F),
    (0x2183, 0x2184),
    (0x24B6, 0x24E9),
    (0x2C00, 0x2C7B),
    (0x2C7E, 0x2CE4),
    (0x2CEB, 0x2CEE),
    (0x2CF2, 0x2CF3),
    (0x2D00, 0x2D25),
    (0x2D27, 0x2D27),
    (0x2D2D, 0x2D2D),
    (0xA640, 0xA66D),
    (0xA680, 0xA69B),
    (0xA722, 0xA76F),
    (0xA771, 0xA787),
    (0xA78B, 0xA78E),
    (0xA790, 0xA7CD),
    (0xA7D0, 0xA7D1),
    (0xA7D3, 0xA7D3),
    (0xA7D5, 0xA7DC),
    (0xA7F5, 0xA7F6),
    (0xA7FA, 0xA7FA),
    (0xAB30, 0xAB5A),
    (0xAB60, 0xAB68),
    (0xAB70, 0xABBF),
    (0xFB00, 0xFB06),
    (0xFB13, 0xFB17),
    (0xFF21, 0xFF3A),
    (0xFF41, 0xFF5A),
    (0x10400, 0x1044F),
    (0x104B0, 0x104D3),
    (0x104D8, 0x104FB),
    (0x10570, 0x1057A),
    (0x1057C, 0x1058A),
    (0x1058C, 0x10592),
    (0x10594, 0x10595),
    (0x10597, 0x105A1),
    (0x105A3, 0x105B1),
    (0x105B3, 0x105B9),
    (0x105BB, 0x105BC),
    (0x10C80, 0x10CB2),
    (0x10CC0, 0x10CF2),
    (0x10D50, 0x10D65),
    (0x10D70, 0x10D85),
    (0x118A0, 0x118DF),
    (0x16E40, 0x16E7F),
    (0x1D400, 0x1D454),
    (0x1D456, 0x1D49C),
    (0x1D49E, 0x1D49F),
    (0x1D4A2, 0x1D4A2),
    (0x1D4A5, 0x1D4A6),
    (0x1D4A9, 0x1D4AC),
    (0x1D4AE, 0x1D4B9),
    (0x1D4BB, 0x1D4BB),
    (0x1D4BD, 0x1D4C3),
    (0x1D4C5, 0x1D505),
    (0x1D507, 0x1D50A),
    (0x1D50D, 0x1D514),
    (0x1D516, 0x1D51C),
    (0x1D51E, 0x1D539),
    (0x1D53B, 0x1D53E),
    (0x1D540, 0x1D544),
    (0x1D546, 0x1D546),
    (0x1D54A, 0x1D550),
    (0x1D552, 0x1D6A5),
    (0x1D6A8, 0x1D6C0),
    (0x1D6C2, 0x1D6DA),
    (0x1D6DC, 0x1D6FA),
    (0x1D6FC, 0x1D714),
    (0x1D716, 0x1D734),
    (0x1D736, 0x1D74E),
    (0x1D750, 0x1D76E),
    (0x1D770, 0x1D788),
    (0x1D78A, 0x1D7A8),
    (0x1D7AA, 0x1D7C2),
    (0x1D7C4, 0x1D7CB),
    (0x1DF00, 0x1DF09),
    (0x1DF0B, 0x1DF1E),
    (0x1DF25, 0x1DF2A),
    (0x1E900, 0x1E943),
    (0x1F130, 0x1F149),
    (0x1F150, 0x1F169),
    (0x1F170, 0x1F189),
];

const CASE_IGNORABLE_RANGES: &[(u32, u32)] = &[
    (0x27, 0x27),
    (0x2E, 0x2E),
    (0x3A, 0x3A),
    (0x5E, 0x5E),
    (0x60, 0x60),
    (0xA8, 0xA8),
    (0xAD, 0xAD),
    (0xAF, 0xAF),
    (0xB4, 0xB4),
    (0xB7, 0xB8),
    (0x2B0, 0x36F),
    (0x374, 0x375),
    (0x37A, 0x37A),
    (0x384, 0x385),
    (0x387, 0x387),
    (0x483, 0x489),
    (0x559, 0x559),
    (0x55F, 0x55F),
    (0x591, 0x5BD),
    (0x5BF, 0x5BF),
    (0x5C1, 0x5C2),
    (0x5C4, 0x5C5),
    (0x5C7, 0x5C7),
    (0x5F4, 0x5F4),
    (0x600, 0x605),
    (0x610, 0x61A),
    (0x61C, 0x61C),
    (0x640, 0x640),
    (0x64B, 0x65F),
    (0x670, 0x670),
    (0x6D6, 0x6DD),
    (0x6DF, 0x6E8),
    (0x6EA, 0x6ED),
    (0x70F, 0x70F),
    (0x711, 0x711),
    (0x730, 0x74A),
    (0x7A6, 0x7B0),
    (0x7EB, 0x7F5),
    (0x7FA, 0x7FA),
    (0x7FD, 0x7FD),
    (0x816, 0x82D),
    (0x859, 0x85B),
    (0x888, 0x888),
    (0x890, 0x891),
    (0x897, 0x89F),
    (0x8C9, 0x902),
    (0x93A, 0x93A),
    (0x93C, 0x93C),
    (0x941, 0x948),
    (0x94D, 0x94D),
    (0x951, 0x957),
    (0x962, 0x963),
    (0x971, 0x971),
    (0x981, 0x981),
    (0x9BC, 0x9BC),
    (0x9C1, 0x9C4),
    (0x9CD, 0x9CD),
    (0x9E2, 0x9E3),
    (0x9FE, 0x9FE),
    (0xA01, 0xA02),
    (0xA3C, 0xA3C),
    (0xA41, 0xA42),
    (0xA47, 0xA48),
    (0xA4B, 0xA4D),
    (0xA51, 0xA51),
    (0xA70, 0xA71),
    (0xA75, 0xA75),
    (0xA81, 0xA82),
    (0xABC, 0xABC),
    (0xAC1, 0xAC5),
    (0xAC7, 0xAC8),
    (0xACD, 0xACD),
    (0xAE2, 0xAE3),
    (0xAFA, 0xAFF),
    (0xB01, 0xB01),
    (0xB3C, 0xB3C),
    (0xB3F, 0xB3F),
    (0xB41, 0xB44),
    (0xB4D, 0xB4D),
    (0xB55, 0xB56),
    (0xB62, 0xB63),
    (0xB82, 0xB82),
    (0xBC0, 0xBC0),
    (0xBCD, 0xBCD),
    (0xC00, 0xC00),
    (0xC04, 0xC04),
    (0xC3C, 0xC3C),
    (0xC3E, 0xC40),
    (0xC46, 0xC48),
    (0xC4A, 0xC4D),
    (0xC55, 0xC56),
    (0xC62, 0xC63),
    (0xC81, 0xC81),
    (0xCBC, 0xCBC),
    (0xCBF, 0xCBF),
    (0xCC6, 0xCC6),
    (0xCCC, 0xCCD),
    (0xCE2, 0xCE3),
    (0xD00, 0xD01),
    (0xD3B, 0xD3C),
    (0xD41, 0xD44),
    (0xD4D, 0xD4D),
    (0xD62, 0xD63),
    (0xD81, 0xD81),
    (0xDCA, 0xDCA),
    (0xDD2, 0xDD4),
    (0xDD6, 0xDD6),
    (0xE31, 0xE31),
    (0xE34, 0xE3A),
    (0xE46, 0xE4E),
    (0xEB1, 0xEB1),
    (0xEB4, 0xEBC),
    (0xEC6, 0xEC6),
    (0xEC8, 0xECE),
    (0xF18, 0xF19),
    (0xF35, 0xF35),
    (0xF37, 0xF37),
    (0xF39, 0xF39),
    (0xF71, 0xF7E),
    (0xF80, 0xF84),
    (0xF86, 0xF87),
    (0xF8D, 0xF97),
    (0xF99, 0xFBC),
    (0xFC6, 0xFC6),
    (0x102D, 0x1030),
    (0x1032, 0x1037),
    (0x1039, 0x103A),
    (0x103D, 0x103E),
    (0x1058, 0x1059),
    (0x105E, 0x1060),
    (0x1071, 0x1074),
    (0x1082, 0x1082),
    (0x1085, 0x1086),
    (0x108D, 0x108D),
    (0x109D, 0x109D),
    (0x10FC, 0x10FC),
    (0x135D, 0x135F),
    (0x1712, 0x1714),
    (0x1732, 0x1733),
    (0x1752, 0x1753),
    (0x1772, 0x1773),
    (0x17B4, 0x17B5),
    (0x17B7, 0x17BD),
    (0x17C6, 0x17C6),
    (0x17C9, 0x17D3),
    (0x17D7, 0x17D7),
    (0x17DD, 0x17DD),
    (0x180B, 0x180F),
    (0x1843, 0x1843),
    (0x1885, 0x1886),
    (0x18A9, 0x18A9),
    (0x1920, 0x1922),
    (0x1927, 0x1928),
    (0x1932, 0x1932),
    (0x1939, 0x193B),
    (0x1A17, 0x1A18),
    (0x1A1B, 0x1A1B),
    (0x1A56, 0x1A56),
    (0x1A58, 0x1A5E),
    (0x1A60, 0x1A60),
    (0x1A62, 0x1A62),
    (0x1A65, 0x1A6C),
    (0x1A73, 0x1A7C),
    (0x1A7F, 0x1A7F),
    (0x1AA7, 0x1AA7),
    (0x1AB0, 0x1ACE),
    (0x1B00, 0x1B03),
    (0x1B34, 0x1B34),
    (0x1B36, 0x1B3A),
    (0x1B3C, 0x1B3C),
    (0x1B42, 0x1B42),
    (0x1B6B, 0x1B73),
    (0x1B80, 0x1B81),
    (0x1BA2, 0x1BA5),
    (0x1BA8, 0x1BA9),
    (0x1BAB, 0x1BAD),
    (0x1BE6, 0x1BE6),
    (0x1BE8, 0x1BE9),
    (0x1BED, 0x1BED),
    (0x1BEF, 0x1BF1),
    (0x1C2C, 0x1C33),
    (0x1C36, 0x1C37),
    (0x1C78, 0x1C7D),
    (0x1CD0, 0x1CD2),
    (0x1CD4, 0x1CE0),
    (0x1CE2, 0x1CE8),
    (0x1CED, 0x1CED),
    (0x1CF4, 0x1CF4),
    (0x1CF8, 0x1CF9),
    (0x1D2C, 0x1D6A),
    (0x1D78, 0x1D78),
    (0x1D9B, 0x1DFF),
    (0x1FBD, 0x1FBD),
    (0x1FBF, 0x1FC1),
    (0x1FCD, 0x1FCF),
    (0x1FDD, 0x1FDF),
    (0x1FED, 0x1FEF),
    (0x1FFD, 0x1FFE),
    (0x200B, 0x200F),
    (0x2018, 0x2019),
    (0x2024, 0x2024),
    (0x2027, 0x2027),
    (0x202A, 0x202E),
    (0x2060, 0x2064),
    (0x2066, 0x206F),
    (0x2071, 0x2071),
    (0x207F, 0x207F),
    (0x2090, 0x209C),
    (0x20D0, 0x20F0),
    (0x2C7C, 0x2C7D),
    (0x2CEF, 0x2CF1),
    (0x2D6F, 0x2D6F),
    (0x2D7F, 0x2D7F),
    (0x2DE0, 0x2DFF),
    (0x2E2F, 0x2E2F),
    (0x3005, 0x3005),
    (0x302A, 0x302D),
    (0x3031, 0x3035),
    (0x303B, 0x303B),
    (0x3099, 0x309E),
    (0x30FC, 0x30FE),
    (0xA015, 0xA015),
    (0xA4F8, 0xA4FD),
    (0xA60C, 0xA60C),
    (0xA66F, 0xA672),
    (0xA674, 0xA67D),
    (0xA67F, 0xA67F),
    (0xA69C, 0xA69F),
    (0xA6F0, 0xA6F1),
    (0xA700, 0xA721),
    (0xA770, 0xA770),
    (0xA788, 0xA78A),
    (0xA7F2, 0xA7F4),
    (0xA7F8, 0xA7F9),
    (0xA802, 0xA802),
    (0xA806, 0xA806),
    (0xA80B, 0xA80B),
    (0xA825, 0xA826),
    (0xA82C, 0xA82C),
    (0xA8C4, 0xA8C5),
    (0xA8E0, 0xA8F1),
    (0xA8FF, 0xA8FF),
    (0xA926, 0xA92D),
    (0xA947, 0xA951),
    (0xA980, 0xA982),
    (0xA9B3, 0xA9B3),
    (0xA9B6, 0xA9B9),
    (0xA9BC, 0xA9BD),
    (0xA9CF, 0xA9CF),
    (0xA9E5, 0xA9E6),
    (0xAA29, 0xAA2E),
    (0xAA31, 0xAA32),
    (0xAA35, 0xAA36),
    (0xAA43, 0xAA43),
    (0xAA4C, 0xAA4C),
    (0xAA70, 0xAA70),
    (0xAA7C, 0xAA7C),
    (0xAAB0, 0xAAB0),
    (0xAAB2, 0xAAB4),
    (0xAAB7, 0xAAB8),
    (0xAABE, 0xAABF),
    (0xAAC1, 0xAAC1),
    (0xAADD, 0xAADD),
    (0xAAEC, 0xAAED),
    (0xAAF3, 0xAAF4),
    (0xAAF6, 0xAAF6),
    (0xAB5B, 0xAB5F),
    (0xAB69, 0xAB6B),
    (0xABE5, 0xABE5),
    (0xABE8, 0xABE8),
    (0xABED, 0xABED),
    (0xFB1E, 0xFB1E),
    (0xFBB2, 0xFBC2),
    (0xFE00, 0xFE0F),
    (0xFE13, 0xFE13),
    (0xFE20, 0xFE2F),
    (0xFE52, 0xFE52),
    (0xFE55, 0xFE55),
    (0xFEFF, 0xFEFF),
    (0xFF07, 0xFF07),
    (0xFF0E, 0xFF0E),
    (0xFF1A, 0xFF1A),
    (0xFF3E, 0xFF3E),
    (0xFF40, 0xFF40),
    (0xFF70, 0xFF70),
    (0xFF9E, 0xFF9F),
    (0xFFE3, 0xFFE3),
    (0xFFF9, 0xFFFB),
    (0x101FD, 0x101FD),
    (0x102E0, 0x102E0),
    (0x10376, 0x1037A),
    (0x10780, 0x10785),
    (0x10787, 0x107B0),
    (0x107B2, 0x107BA),
    (0x10A01, 0x10A03),
    (0x10A05, 0x10A06),
    (0x10A0C, 0x10A0F),
    (0x10A38, 0x10A3A),
    (0x10A3F, 0x10A3F),
    (0x10AE5, 0x10AE6),
    (0x10D24, 0x10D27),
    (0x10D4E, 0x10D4E),
    (0x10D69, 0x10D6D),
    (0x10D6F, 0x10D6F),
    (0x10EAB, 0x10EAC),
    (0x10EFC, 0x10EFF),
    (0x10F46, 0x10F50),
    (0x10F82, 0x10F85),
    (0x11001, 0x11001),
    (0x11038, 0x11046),
    (0x11070, 0x11070),
    (0x11073, 0x11074),
    (0x1107F, 0x11081),
    (0x110B3, 0x110B6),
    (0x110B9, 0x110BA),
    (0x110BD, 0x110BD),
    (0x110C2, 0x110C2),
    (0x110CD, 0x110CD),
    (0x11100, 0x11102),
    (0x11127, 0x1112B),
    (0x1112D, 0x11134),
    (0x11173, 0x11173),
    (0x11180, 0x11181),
    (0x111B6, 0x111BE),
    (0x111C9, 0x111CC),
    (0x111CF, 0x111CF),
    (0x1122F, 0x11231),
    (0x11234, 0x11234),
    (0x11236, 0x11237),
    (0x1123E, 0x1123E),
    (0x11241, 0x11241),
    (0x112DF, 0x112DF),
    (0x112E3, 0x112EA),
    (0x11300, 0x11301),
    (0x1133B, 0x1133C),
    (0x11340, 0x11340),
    (0x11366, 0x1136C),
    (0x11370, 0x11374),
    (0x113BB, 0x113C0),
    (0x113CE, 0x113CE),
    (0x113D0, 0x113D0),
    (0x113D2, 0x113D2),
    (0x113E1, 0x113E2),
    (0x11438, 0x1143F),
    (0x11442, 0x11444),
    (0x11446, 0x11446),
    (0x1145E, 0x1145E),
    (0x114B3, 0x114B8),
    (0x114BA, 0x114BA),
    (0x114BF, 0x114C0),
    (0x114C2, 0x114C3),
    (0x115B2, 0x115B5),
    (0x115BC, 0x115BD),
    (0x115BF, 0x115C0),
    (0x115DC, 0x115DD),
    (0x11633, 0x1163A),
    (0x1163D, 0x1163D),
    (0x1163F, 0x11640),
    (0x116AB, 0x116AB),
    (0x116AD, 0x116AD),
    (0x116B0, 0x116B5),
    (0x116B7, 0x116B7),
    (0x1171D, 0x1171D),
    (0x1171F, 0x1171F),
    (0x11722, 0x11725),
    (0x11727, 0x1172B),
    (0x1182F, 0x11837),
    (0x11839, 0x1183A),
    (0x1193B, 0x1193C),
    (0x1193E, 0x1193E),
    (0x11943, 0x11943),
    (0x119D4, 0x119D7),
    (0x119DA, 0x119DB),
    (0x119E0, 0x119E0),
    (0x11A01, 0x11A0A),
    (0x11A33, 0x11A38),
    (0x11A3B, 0x11A3E),
    (0x11A47, 0x11A47),
    (0x11A51, 0x11A56),
    (0x11A59, 0x11A5B),
    (0x11A8A, 0x11A96),
    (0x11A98, 0x11A99),
    (0x11C30, 0x11C36),
    (0x11C38, 0x11C3D),
    (0x11C3F, 0x11C3F),
    (0x11C92, 0x11CA7),
    (0x11CAA, 0x11CB0),
    (0x11CB2, 0x11CB3),
    (0x11CB5, 0x11CB6),
    (0x11D31, 0x11D36),
    (0x11D3A, 0x11D3A),
    (0x11D3C, 0x11D3D),
    (0x11D3F, 0x11D45),
    (0x11D47, 0x11D47),
    (0x11D90, 0x11D91),
    (0x11D95, 0x11D95),
    (0x11D97, 0x11D97),
    (0x11EF3, 0x11EF4),
    (0x11F00, 0x11F01),
    (0x11F36, 0x11F3A),
    (0x11F40, 0x11F40),
    (0x11F42, 0x11F42),
    (0x11F5A, 0x11F5A),
    (0x13430, 0x13440),
    (0x13447, 0x13455),
    (0x1611E, 0x16129),
    (0x1612D, 0x1612F),
    (0x16AF0, 0x16AF4),
    (0x16B30, 0x16B36),
    (0x16B40, 0x16B43),
    (0x16D40, 0x16D42),
    (0x16D6B, 0x16D6C),
    (0x16F4F, 0x16F4F),
    (0x16F8F, 0x16F9F),
    (0x16FE0, 0x16FE1),
    (0x16FE3, 0x16FE4),
    (0x1AFF0, 0x1AFF3),
    (0x1AFF5, 0x1AFFB),
    (0x1AFFD, 0x1AFFE),
    (0x1BC9D, 0x1BC9E),
    (0x1BCA0, 0x1BCA3),
    (0x1CF00, 0x1CF2D),
    (0x1CF30, 0x1CF46),
    (0x1D167, 0x1D169),
    (0x1D173, 0x1D182),
    (0x1D185, 0x1D18B),
    (0x1D1AA, 0x1D1AD),
    (0x1D242, 0x1D244),
    (0x1DA00, 0x1DA36),
    (0x1DA3B, 0x1DA6C),
    (0x1DA75, 0x1DA75),
    (0x1DA84, 0x1DA84),
    (0x1DA9B, 0x1DA9F),
    (0x1DAA1, 0x1DAAF),
    (0x1E000, 0x1E006),
    (0x1E008, 0x1E018),
    (0x1E01B, 0x1E021),
    (0x1E023, 0x1E024),
    (0x1E026, 0x1E02A),
    (0x1E030, 0x1E06D),
    (0x1E08F, 0x1E08F),
    (0x1E130, 0x1E13D),
    (0x1E2AE, 0x1E2AE),
    (0x1E2EC, 0x1E2EF),
    (0x1E4EB, 0x1E4EF),
    (0x1E5EE, 0x1E5EF),
    (0x1E8D0, 0x1E8D6),
    (0x1E944, 0x1E94B),
    (0x1F3FB, 0x1F3FF),
    (0xE0001, 0xE0001),
    (0xE0020, 0xE007F),
    (0xE0100, 0xE01EF),
];

fn in_codepoint_ranges(code: u32, ranges: &[(u32, u32)]) -> bool {
    ranges
        .iter()
        .any(|&(start, end)| (start..=end).contains(&code))
}

fn is_cased_char(c: char) -> bool {
    in_codepoint_ranges(c as u32, CASED_RANGES)
}

fn is_case_ignorable_char(c: char) -> bool {
    in_codepoint_ranges(c as u32, CASE_IGNORABLE_RANGES)
}

fn py_lower(text: &str) -> String {
    // Python's str.lower only needs the per-character mapping unless the string
    // contains a final-sigma position; that is the only context-sensitive rule,
    // so the expensive char-vector scan stays out of the common path.
    if !text.contains('\u{03A3}') {
        return text.to_lowercase();
    }
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len());
    for (index, &c) in chars.iter().enumerate() {
        if c == '\u{03A3}' {
            let mut preceded_cased = false;
            let mut j = index;
            while j > 0 {
                j -= 1;
                let prev = chars[j];
                if is_case_ignorable_char(prev) {
                    continue;
                }
                preceded_cased = is_cased_char(prev);
                break;
            }
            let mut followed_cased = false;
            let mut k = index + 1;
            while k < chars.len() {
                let next = chars[k];
                if is_case_ignorable_char(next) {
                    k += 1;
                    continue;
                }
                followed_cased = is_cased_char(next);
                break;
            }
            if preceded_cased && !followed_cased {
                out.push('\u{03C2}');
            } else {
                out.push('\u{03C3}');
            }
        } else {
            for lower in c.to_lowercase() {
                out.push(lower);
            }
        }
    }
    out
}

fn decimal_chars_canonical(chars: &[char]) -> Option<String> {
    let mut out = String::with_capacity(chars.len());
    for c in chars {
        let digit = decimal_digit(*c)?;
        out.push(char::from(b'0' + digit));
    }
    let trimmed = out.trim_start_matches('0');
    if trimmed.is_empty() {
        Some("0".to_string())
    } else {
        Some(trimmed.to_string())
    }
}

fn canonical_digits_value(canonical: &str) -> Value {
    if canonical == "0" {
        return json!(0);
    }
    if let Ok(value) = canonical.parse::<u64>() {
        if value <= i64::MAX as u64 {
            return json!(value as i64);
        }
        return json!(value);
    }
    json!({"$int": canonical})
}

fn u128_to_value(value: u128) -> Value {
    if value <= i64::MAX as u128 {
        json!(value as i64)
    } else if value <= u64::MAX as u128 {
        json!(value as u64)
    } else {
        json!({"$int": value.to_string()})
    }
}

fn canonical_date_value(year: u128, month: u128, day: u128, seq: u128) -> Value {
    u128_to_value(year * 10_000_000 + month * 100_000 + day * 1_000 + seq)
}

fn py_int_value_from_digits(text: &str) -> Result<Value, String> {
    let chars: Vec<char> = text.chars().collect();
    let Some(canonical) = decimal_chars_canonical(&chars) else {
        return Err(format!(
            "ValueError: invalid literal for int() with base 10: '{text}'"
        ));
    };
    Ok(canonical_digits_value(&canonical))
}

fn digits_slice_u128(chars: &[char]) -> Result<u128, String> {
    let mut value: u128 = 0;
    for c in chars {
        let Some(digit) = decimal_digit(*c) else {
            let text: String = chars.iter().collect();
            return Err(format!(
                "ValueError: invalid literal for int() with base 10: '{text}'"
            ));
        };
        value = value * 10 + u128::from(digit);
    }
    Ok(value)
}

fn normalize_build_num(num_str: &str) -> Result<Value, String> {
    if num_str.is_empty() || !py_isdigit(num_str) {
        return Ok(json!(0));
    }
    let stripped = py_strip(num_str);
    let chars: Vec<char> = stripped.chars().collect();
    if chars.len() == 9 {
        let dd = digits_slice_u128(&chars[0..2])?;
        let mm = digits_slice_u128(&chars[2..4])?;
        let yy = digits_slice_u128(&chars[4..6])?;
        let nnn = digits_slice_u128(&chars[6..9])?;
        if (1..=31).contains(&dd) && (1..=12).contains(&mm) {
            let year = if yy < 100 { 2000 + yy } else { yy };
            return Ok(canonical_date_value(year, mm, dd, nnn));
        }
    }
    if chars.len() == 8 {
        let y1 = digits_slice_u128(&chars[0..4])?;
        let m1 = digits_slice_u128(&chars[4..6])?;
        let d1 = digits_slice_u128(&chars[6..8])?;
        if y1 >= 2020 && (1..=12).contains(&m1) && (1..=31).contains(&d1) {
            return Ok(canonical_date_value(y1, m1, d1, 0));
        }
        let d2 = digits_slice_u128(&chars[0..2])?;
        let m2 = digits_slice_u128(&chars[2..4])?;
        let y2 = digits_slice_u128(&chars[4..8])?;
        if (1..=31).contains(&d2) && (1..=12).contains(&m2) && y2 >= 2020 {
            return Ok(canonical_date_value(y2, m2, d2, 0));
        }
    }
    match decimal_chars_canonical(&chars) {
        Some(canonical) => Ok(canonical_digits_value(&canonical)),
        None => Ok(json!(0)),
    }
}

fn first_decimal_run(text: &str) -> Option<String> {
    let mut run = String::new();
    for c in text.chars() {
        if let Some(digit) = decimal_digit(c) {
            run.push(char::from(b'0' + digit));
        } else if !run.is_empty() {
            break;
        }
    }
    if run.is_empty() { None } else { Some(run) }
}

fn regex_extract_semver() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        // INFALLIBLE: constant regex pattern is valid.
        Regex::new(r"\A\d{8}\+[a-zA-Z0-9_İıſK\-]+-(.+)\z").expect("extract_semver regex compiles")
    })
}

fn ci_ascii_word(word: &str) -> String {
    let mut pattern = String::new();
    for c in word.chars() {
        match c {
            'i' => pattern.push_str("[iIİı]"),
            's' => pattern.push_str("[sSſ]"),
            'k' => pattern.push_str("[kKK]"),
            'a'..='z' => {
                pattern.push('[');
                pattern.push(c);
                pattern.push(c.to_ascii_uppercase());
                pattern.push(']');
            }
            other => pattern.push(other),
        }
    }
    pattern
}

fn regex_parse_version() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        let keywords = format!(
            "{}|{}|{}|{}|{}[_\\-]?{}|{}|{}|{}|{}",
            ci_ascii_word("dev"),
            ci_ascii_word("alpha"),
            ci_ascii_word("beta"),
            ci_ascii_word("rc"),
            ci_ascii_word("release"),
            ci_ascii_word("candidate"),
            ci_ascii_word("hotfix"),
            ci_ascii_word("testing"),
            ci_ascii_word("canary"),
            ci_ascii_word("test"),
        );
        let pattern = format!(
            r"\A(\d+)(?:\.(\d+))?(?:\.(\d+))?(?:[._\-]?({keywords})(\d*)|-([a-zA-Z0-9.İıſK]+))?\z"
        );
        // INFALLIBLE: pattern is assembled from fixed regex fragments.
        Regex::new(&pattern).expect("parse_version regex compiles")
    })
}

fn pre_weight(pre_type: &str) -> Option<i64> {
    match pre_type {
        "hotfix" => Some(1),
        "rc" | "release_candidate" | "releasecandidate" => Some(-1),
        "beta" => Some(-2),
        "dev" => Some(-3),
        "canary" | "testing" | "alpha" | "test" => Some(-4),
        _ => None,
    }
}

fn matches_word_at(chars: &[char], start: usize, word: &str) -> Option<usize> {
    let word_chars: Vec<char> = word.chars().collect();
    let end = start.checked_add(word_chars.len())?;
    if end > chars.len() {
        return None;
    }
    if chars[start..end]
        .iter()
        .zip(word_chars.iter())
        .all(|(left, right)| left == right)
    {
        Some(end)
    } else {
        None
    }
}

fn fold_ignorecase_specials(text: &str) -> Vec<char> {
    text.chars()
        .map(|c| match c {
            'ſ' => 's',
            'ı' => 'i',
            'K' => 'k',
            other => other,
        })
        .collect()
}

fn has_ignorecase_boundary(chars: &[char], start: usize, end: usize) -> bool {
    let left_ok = start == 0 || !chars[start - 1].is_ascii_alphabetic();
    let right_ok = end >= chars.len() || !chars[end].is_ascii_alphabetic();
    left_ok && right_ok
}

fn has_lowercase_boundary(chars: &[char], start: usize, end: usize) -> bool {
    let left_ok = start == 0 || !chars[start - 1].is_ascii_lowercase();
    let right_ok = end >= chars.len() || !chars[end].is_ascii_lowercase();
    left_ok && right_ok
}

fn contains_canary_tag(text: &str) -> bool {
    let chars = fold_ignorecase_specials(text);
    for start in 0..chars.len() {
        if start > 0 && chars[start - 1].is_ascii_alphabetic() {
            continue;
        }
        for word in ["canary", "testing", "devtest"] {
            if let Some(end) = matches_word_at(&chars, start, word)
                && has_ignorecase_boundary(&chars, start, end)
            {
                return true;
            }
        }
        if let Some(after_release) = matches_word_at(&chars, start, "release") {
            let mut j = after_release;
            if j < chars.len() && (chars[j] == '_' || chars[j] == '-') {
                j += 1;
            }
            if let Some(end) = matches_word_at(&chars, j, "candidate")
                && has_ignorecase_boundary(&chars, start, end)
            {
                return true;
            }
        }
    }
    false
}

fn contains_beta_tag(text: &str) -> bool {
    let chars = fold_ignorecase_specials(text);
    for start in 0..chars.len() {
        if start > 0 && chars[start - 1].is_ascii_alphabetic() {
            continue;
        }
        for word in ["beta", "dev", "rc", "candidate"] {
            if let Some(end) = matches_word_at(&chars, start, word)
                && has_ignorecase_boundary(&chars, start, end)
            {
                return true;
            }
        }
    }
    false
}

fn contains_ascii_word(text: &str, word: &str) -> bool {
    let chars: Vec<char> = text.chars().collect();
    for start in 0..chars.len() {
        if start > 0 && chars[start - 1].is_ascii_lowercase() {
            continue;
        }
        if let Some(end) = matches_word_at(&chars, start, word)
            && has_lowercase_boundary(&chars, start, end)
        {
            return true;
        }
    }
    false
}

fn contains_rc_or_release_candidate(text: &str) -> bool {
    let chars: Vec<char> = text.chars().collect();
    for start in 0..chars.len() {
        if start > 0 && chars[start - 1].is_ascii_lowercase() {
            continue;
        }
        if let Some(end) = matches_word_at(&chars, start, "rc")
            && has_lowercase_boundary(&chars, start, end)
        {
            return true;
        }
        if let Some(after_release) = matches_word_at(&chars, start, "release") {
            let mut j = after_release;
            if j < chars.len() && (chars[j] == '_' || chars[j] == '-') {
                j += 1;
            }
            if let Some(end) = matches_word_at(&chars, j, "candidate")
                && has_lowercase_boundary(&chars, start, end)
            {
                return true;
            }
        }
    }
    false
}

/// Port of `normalize_update_server` (`src/utils/version.py:20`).
///
/// `raw` defaults to `None` in the source.
pub fn normalize_update_server(raw: Option<String>) -> Result<String, String> {
    let value = raw.unwrap_or_default();
    let val = py_lower(py_strip(&value));
    if matches!(val.as_str(), "auto" | "github" | "r2") {
        Ok(val)
    } else {
        Ok("auto".to_string())
    }
}

/// Port of `get_r2_channel_manifest_url` (`src/utils/version.py:26`).
pub fn get_r2_channel_manifest_url(channel: String) -> Result<String, String> {
    let source = if channel.is_empty() {
        "stable".to_string()
    } else {
        channel
    };
    let lowered = py_lower(py_strip(&source));
    let clean = if lowered.is_empty() {
        "stable".to_string()
    } else {
        lowered
    };
    let base = R2_RELEASES_PUBLIC_URL.trim_end_matches('/');
    Ok(format!("{base}/releases/channels/{clean}.json"))
}

/// Port of `extract_semver` (`src/utils/version.py:127`).
pub fn extract_semver(raw_version: String) -> Result<String, String> {
    if raw_version.is_empty() {
        return Ok(String::new());
    }
    let mut v = py_strip(&raw_version).to_string();
    if let Some(caps) = regex_extract_semver().captures(&v) {
        if let Some(group) = caps.get(1) {
            v = py_strip(group.as_str()).to_string();
        }
    } else if let Some((_, rest)) = v.split_once("+ASSella-") {
        v = py_strip(rest).to_string();
    } else if let Some((_, rest)) = v.split_once("+assella-") {
        v = py_strip(rest).to_string();
    }
    let stripped_leading = {
        let mut chars = v.chars();
        match chars.next() {
            Some(first) if first == 'v' || first == 'V' => {
                let next_is_digit = chars
                    .as_str()
                    .chars()
                    .next()
                    .is_some_and(|c| decimal_digit(c).is_some());
                if next_is_digit {
                    Some(chars.as_str().to_string())
                } else {
                    None
                }
            }
            _ => None,
        }
    };
    if let Some(value) = stripped_leading {
        v = value;
    }
    Ok(v)
}

/// Port of `parse_version` (`src/utils/version.py:197`).
pub fn parse_version(v_str: String) -> Result<Value, String> {
    if v_str.is_empty() {
        return Ok(json!({"$tuple": [0, 0, 0, 0, 0]}));
    }
    let v = py_strip(&extract_semver(v_str)?).to_string();
    let Some(caps) = regex_parse_version().captures(&v) else {
        return Ok(json!({"$tuple": [0, 0, 0, 0, 0]}));
    };
    let major = match caps.get(1) {
        Some(m) => py_int_value_from_digits(m.as_str())?,
        None => json!(0),
    };
    let minor = match caps.get(2) {
        Some(m) => py_int_value_from_digits(m.as_str())?,
        None => json!(0),
    };
    let patch = match caps.get(3) {
        Some(m) => py_int_value_from_digits(m.as_str())?,
        None => json!(0),
    };
    let pre_type = caps
        .get(4)
        .map(|m| py_lower(m.as_str()).replace('-', "_"))
        .unwrap_or_default();
    let pre_num_str = caps.get(5).map(|m| m.as_str()).unwrap_or("");
    let pre_extra = caps
        .get(6)
        .map(|m| py_lower(m.as_str()))
        .unwrap_or_default();

    let pre_val: i64;
    let pre_num: Value;
    if let Some(weight) = pre_weight(&pre_type) {
        pre_val = weight;
        pre_num = if pre_num_str.is_empty() {
            json!(1)
        } else {
            normalize_build_num(pre_num_str)?
        };
    } else if pre_type.contains("hotfix") || pre_extra.contains("hotfix") {
        pre_val = 1;
        let combined = format!("{pre_type}{pre_extra}");
        pre_num = match first_decimal_run(&combined) {
            Some(digits) => normalize_build_num(&digits)?,
            None => json!(1),
        };
    } else if !pre_type.is_empty() || !pre_extra.is_empty() {
        if contains_canary_tag(&pre_extra) {
            pre_val = -4;
        } else if contains_ascii_word(&pre_extra, "dev") {
            pre_val = -3;
        } else if contains_ascii_word(&pre_extra, "beta") {
            pre_val = -2;
        } else if contains_rc_or_release_candidate(&pre_extra) {
            pre_val = -1;
        } else {
            pre_val = -5;
        }
        pre_num = match first_decimal_run(&pre_extra) {
            Some(digits) => normalize_build_num(&digits)?,
            None => json!(0),
        };
    } else {
        pre_val = 0;
        pre_num = json!(0);
    }

    Ok(json!({"$tuple": [major, minor, patch, pre_val, pre_num]}))
}

/// Port of `get_branch_from_version` (`src/utils/version.py:267`).
pub fn get_branch_from_version(ver_str: String) -> Result<String, String> {
    let v = py_lower(&extract_semver(ver_str)?);
    if contains_canary_tag(&v) {
        return Ok("canary".to_string());
    }
    if contains_beta_tag(&v) {
        return Ok("beta".to_string());
    }
    Ok("main".to_string())
}
