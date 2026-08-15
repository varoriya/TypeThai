//! Lightweight, offline language plausibility scoring.
//!
//! The strongest and cheapest signal for "wrong layout" detection is Thai
//! sequence validity: English typed while the Thai layout is active almost
//! always produces Thai text with impossible combining sequences (a tone mark
//! or upper/lower vowel with no preceding consonant). We combine that with a
//! small embedded English word list and simple structural checks.

use once_cell::sync::Lazy;
use std::collections::HashSet;

/// ~10k most common English words (one per line). Used as a positive signal
/// that a Latin string is genuine English. Source: google-10000-english
/// (see THIRD_PARTY_NOTICES.md); only the bare word list is used.
const COMMON_EN_WORDS: &str = include_str!("data/en_words.txt");

static EN_WORDS: Lazy<HashSet<&'static str>> =
    Lazy::new(|| COMMON_EN_WORDS.split_whitespace().collect());

fn is_thai(c: char) -> bool {
    ('\u{0E00}'..='\u{0E7F}').contains(&c)
}

/// Thai consonants (ก–ฮ, which already includes ฤ and ฦ as bases).
fn is_thai_consonant(c: char) -> bool {
    matches!(c, '\u{0E01}'..='\u{0E2E}')
}

/// Combining marks that MUST follow a base consonant: upper/lower vowels,
/// tone marks, phinthu and thanthakhat.
fn is_thai_above_below(c: char) -> bool {
    matches!(
        c,
        'ั' | 'ิ' | 'ี' | 'ึ' | 'ื' | 'ุ' | 'ู' | '็' | '่' | '้' | '๊' | '๋' | '์' | 'ํ' | 'ฺ'
    )
}

/// Leading vowels written before their consonant.
fn is_thai_leading_vowel(c: char) -> bool {
    matches!(c, 'เ' | 'แ' | 'โ' | 'ใ' | 'ไ')
}

/// Returns true if `text` is a structurally valid Thai string. A combining
/// mark with no preceding base, or two stacked combining marks, makes it
/// invalid — a reliable sign the text is really Latin typed on the Thai layer.
pub fn is_valid_thai(text: &str) -> bool {
    let mut prev_base = false; // previous char can carry a combining mark
    let mut prev_combining = false;
    for c in text.chars() {
        if is_thai_above_below(c) {
            if !prev_base || prev_combining {
                // A second stacked upper vowel is invalid; a lone tone mark
                // over another tone mark is invalid. Tone marks may follow a
                // vowel, so only reject a run of two above/below vowels.
                if !prev_base {
                    return false;
                }
            }
            prev_combining = is_upper_lower_vowel(c);
            // base stays true so a tone mark may follow a vowel
            continue;
        }
        if is_thai_leading_vowel(c) || is_thai_consonant(c) {
            prev_base = true;
            prev_combining = false;
            continue;
        }
        if is_thai(c) {
            // spacing vowels (ะ า ำ ๅ), currency, digits, etc.
            prev_base = false;
            prev_combining = false;
            continue;
        }
        // non-Thai character inside a Thai run resets state
        prev_base = false;
        prev_combining = false;
    }
    true
}

fn is_upper_lower_vowel(c: char) -> bool {
    matches!(c, 'ั' | 'ิ' | 'ี' | 'ึ' | 'ื' | 'ุ' | 'ู')
}

/// Fraction of characters in `text` that are Thai.
pub fn thai_ratio(text: &str) -> f32 {
    let total = text.chars().count();
    if total == 0 {
        return 0.0;
    }
    let thai = text.chars().filter(|&c| is_thai(c)).count();
    thai as f32 / total as f32
}

/// True if `text` is a plausible English word: only Latin letters/apostrophe
/// and either present in the word list or containing a vowel.
pub fn is_plausible_english(text: &str) -> bool {
    if text.is_empty() {
        return false;
    }
    if !text.chars().all(|c| c.is_ascii_alphabetic() || c == '\'') {
        return false;
    }
    let lower = text.to_ascii_lowercase();
    if EN_WORDS.contains(lower.as_str()) {
        return true;
    }
    lower.chars().any(|c| matches!(c, 'a' | 'e' | 'i' | 'o' | 'u' | 'y'))
}

/// True if `text` is a known common English word.
pub fn is_known_english(text: &str) -> bool {
    EN_WORDS.contains(text.to_ascii_lowercase().as_str())
}

/// True if `text` can be fully segmented into two or more known English words
/// (e.g. "verygood" -> "very" + "good"). This catches multi-word runs typed on
/// the wrong layout that happen to form structurally valid Thai.
pub fn splits_into_english(text: &str) -> bool {
    let s = text.to_ascii_lowercase();
    if s.len() < 4 || !s.bytes().all(|b| b.is_ascii_alphabetic()) {
        return false;
    }
    let n = s.len();
    // reachable[i] = the prefix s[..i] splits into known words; words[i] counts them.
    let mut reachable = vec![false; n + 1];
    let mut words = vec![0usize; n + 1];
    reachable[0] = true;
    for i in 1..=n {
        for j in 0..i {
            if reachable[j] && (i - j) >= 3 && EN_WORDS.contains(&s[j..i]) {
                reachable[i] = true;
                words[i] = words[j] + 1;
                break;
            }
        }
    }
    reachable[n] && words[n] >= 2
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn valid_thai_word_passes() {
        assert!(is_valid_thai("สวัสดี"));
        assert!(is_valid_thai("ประเทศไทย"));
    }

    #[test]
    fn english_typed_on_thai_is_invalid() {
        // "hello" on the Thai layer -> "้ำสสน": starts with a tone mark.
        assert!(!is_valid_thai("้ำสสน"));
    }

    #[test]
    fn english_detection() {
        assert!(is_known_english("hello"));
        assert!(is_plausible_english("hello"));
        assert!(!is_plausible_english("l;ylfu"));
    }
}
