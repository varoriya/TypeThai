//! Reversible key mapping between US-QWERTY and Thai Kedmanee (เกษมณี).
//!
//! Each physical key produces one Latin character (QWERTY) and one Thai
//! character (Kedmanee), on both the base and the Shift layer. Because the
//! mapping is 1:1 per key, converting a string typed on the "wrong" layout back
//! to the intended layout is lossless.

use once_cell::sync::Lazy;
use std::collections::HashMap;

/// (latin, thai) pairs for every key on both the base and Shift layers.
/// Order follows the physical rows: number row, QWERTY row, ASDF row, ZXCV row.
const PAIRS: &[(char, char)] = &[
    // ----- number row (base) -----
    ('1', 'ๅ'), ('2', '/'), ('3', '-'), ('4', 'ภ'), ('5', 'ถ'),
    ('6', 'ุ'), ('7', 'ึ'), ('8', 'ค'), ('9', 'ต'), ('0', 'จ'),
    ('-', 'ข'), ('=', 'ช'),
    // ----- number row (shift) -----
    ('!', '+'), ('@', '๑'), ('#', '๒'), ('$', '๓'), ('%', '๔'),
    ('^', 'ู'), ('&', '฿'), ('*', '๕'), ('(', '๖'), (')', '๗'),
    ('_', '๘'), ('+', '๙'),
    // ----- QWERTY row (base) -----
    ('q', 'ๆ'), ('w', 'ไ'), ('e', 'ำ'), ('r', 'พ'), ('t', 'ะ'),
    ('y', 'ั'), ('u', 'ี'), ('i', 'ร'), ('o', 'น'), ('p', 'ย'),
    ('[', 'บ'), (']', 'ล'), ('\\', 'ฃ'),
    // ----- QWERTY row (shift) -----
    ('Q', '๐'), ('W', '"'), ('E', 'ฎ'), ('R', 'ฑ'), ('T', 'ธ'),
    ('Y', 'ํ'), ('U', '๊'), ('I', 'ณ'), ('O', 'ฯ'), ('P', 'ญ'),
    ('{', 'ฐ'), ('}', ','), ('|', 'ฅ'),
    // ----- ASDF row (base) -----
    ('a', 'ฟ'), ('s', 'ห'), ('d', 'ก'), ('f', 'ด'), ('g', 'เ'),
    ('h', '้'), ('j', '่'), ('k', 'า'), ('l', 'ส'), (';', 'ว'),
    ('\'', 'ง'),
    // ----- ASDF row (shift) -----
    ('A', 'ฤ'), ('S', 'ฆ'), ('D', 'ฏ'), ('F', 'โ'), ('G', 'ฌ'),
    ('H', '็'), ('J', '๋'), ('K', 'ษ'), ('L', 'ศ'), (':', 'ซ'),
    ('"', '.'),
    // ----- ZXCV row (base) -----
    ('z', 'ผ'), ('x', 'ป'), ('c', 'แ'), ('v', 'อ'), ('b', 'ิ'),
    ('n', 'ื'), ('m', 'ท'), (',', 'ม'), ('.', 'ใ'), ('/', 'ฝ'),
    // ----- ZXCV row (shift) -----
    ('Z', '('), ('X', ')'), ('C', 'ฉ'), ('V', 'ฮ'), ('B', 'ฺ'),
    ('N', '์'), ('M', '?'), ('<', 'ฒ'), ('>', 'ฬ'), ('?', 'ฦ'),
];

static LATIN_TO_THAI: Lazy<HashMap<char, char>> =
    Lazy::new(|| PAIRS.iter().map(|&(l, t)| (l, t)).collect());

static THAI_TO_LATIN: Lazy<HashMap<char, char>> =
    Lazy::new(|| PAIRS.iter().map(|&(l, t)| (t, l)).collect());

/// Convert a string typed on the Latin layer into the Thai it would have
/// produced on the Kedmanee layer. Characters with no mapping pass through.
pub fn latin_to_thai(input: &str) -> String {
    input
        .chars()
        .map(|c| LATIN_TO_THAI.get(&c).copied().unwrap_or(c))
        .collect()
}

/// Convert a string typed on the Thai layer back into the Latin it would have
/// produced on QWERTY. Characters with no mapping pass through.
pub fn thai_to_latin(input: &str) -> String {
    input
        .chars()
        .map(|c| THAI_TO_LATIN.get(&c).copied().unwrap_or(c))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn thai_typed_as_latin_round_trips() {
        // "สวัสดี" typed while the Latin layout is active becomes "l;ylfu".
        assert_eq!(thai_to_latin("สวัสดี"), "l;ylfu");
        assert_eq!(latin_to_thai("l;ylfu"), "สวัสดี");
    }

    #[test]
    fn english_typed_as_thai_round_trips() {
        // "hello" typed while the Thai layout is active becomes "้ำสสน".
        assert_eq!(latin_to_thai("hello"), "้ำสสน");
        assert_eq!(thai_to_latin("้ำสสน"), "hello");
    }

    #[test]
    fn mapping_is_bijective() {
        for &(l, t) in PAIRS {
            assert_eq!(LATIN_TO_THAI[&l], t);
            assert_eq!(THAI_TO_LATIN[&t], l);
        }
    }
}
