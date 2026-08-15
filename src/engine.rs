//! Correction decision engine: given the text a user just typed (as it actually
//! appeared on screen, in whatever layout was active), decide whether it was
//! typed on the wrong layout and, if so, what it should become.

use crate::mapper;
use crate::scorer;

/// Which language the corrected text belongs to — used to switch the OS layout
/// so the user's next word is typed correctly.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TargetLang {
    Thai,
    English,
}

/// The result of analysing a typed word.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Correction {
    pub corrected: String,
    pub target: TargetLang,
}

/// Analyse `typed` and return `Some(Correction)` if it looks like it was typed
/// on the wrong layout, or `None` if it should be left alone.
///
/// `min_len` guards against acting on very short strings where detection is
/// unreliable.
pub fn analyze(typed: &str, min_len: usize) -> Option<Correction> {
    if typed.chars().count() < min_len {
        return None;
    }

    if scorer::thai_ratio(typed) >= 0.5 {
        return analyze_thai(typed);
    }
    analyze_latin(typed)
}

/// Text is mostly Thai. It is English typed on the Thai layer when either it is
/// not structurally valid Thai, or its Latin conversion forms real English
/// words (a compound run like "verygood" can still look like valid Thai).
fn analyze_thai(typed: &str) -> Option<Correction> {
    let latin = mapper::thai_to_latin(typed);

    if scorer::is_known_english(&latin) || scorer::splits_into_english(&latin) {
        return Some(Correction {
            corrected: latin,
            target: TargetLang::English,
        });
    }
    if !scorer::is_valid_thai(typed) && scorer::is_plausible_english(&latin) {
        return Some(Correction {
            corrected: latin,
            target: TargetLang::English,
        });
    }
    None
}

/// Text is mostly Latin — likely Thai typed while the English layer was active.
/// Thai typing maps back to Latin strings that usually contain layout
/// punctuation (`;`, `'`, `[`, digits, ...) which never appears inside English
/// words, so that is a strong, safe signal. Pure-letter strings are only
/// converted when they clearly are not English.
fn analyze_latin(typed: &str) -> Option<Correction> {
    if scorer::is_known_english(typed) {
        return None;
    }
    if !typed.chars().any(|c| c.is_ascii_alphabetic()) {
        return None; // pure digits/symbols — not a word
    }

    let thai = mapper::latin_to_thai(typed);
    if scorer::thai_ratio(&thai) < 0.5 || !scorer::is_valid_thai(&thai) {
        return None;
    }

    let all_letters = typed.chars().all(|c| c.is_ascii_alphabetic() || c == '\'');
    if all_letters && scorer::is_plausible_english(typed) {
        // Only letters and it looks like a real English word — don't touch it.
        return None;
    }

    Some(Correction {
        corrected: thai,
        target: TargetLang::Thai,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fixes_english_typed_on_thai_layout() {
        // User meant "hello" but Thai layout was active -> "้ำสสน".
        let c = analyze("้ำสสน", 2).expect("should correct");
        assert_eq!(c.corrected, "hello");
        assert_eq!(c.target, TargetLang::English);
    }

    #[test]
    fn fixes_thai_typed_on_english_layout() {
        // User meant "สวัสดี" but English layout was active -> "l;ylfu".
        let c = analyze("l;ylfu", 2).expect("should correct");
        assert_eq!(c.corrected, "สวัสดี");
        assert_eq!(c.target, TargetLang::Thai);
    }

    #[test]
    fn fixes_thai_word_with_digit_and_bracket() {
        // "ครับ" typed on the English layer -> "8iy[".
        let c = analyze("8iy[", 2).expect("should correct");
        assert_eq!(c.corrected, "ครับ");
        assert_eq!(c.target, TargetLang::Thai);
    }

    #[test]
    fn fixes_english_compound_that_looks_like_valid_thai() {
        // "verygood" typed on the Thai layer -> "อำพัเนนก", which is
        // structurally valid Thai but segments into "very" + "good".
        let c = analyze("อำพัเนนก", 2).expect("should correct");
        assert_eq!(c.corrected, "verygood");
        assert_eq!(c.target, TargetLang::English);
    }

    #[test]
    fn fixes_real_english_words_typed_on_thai_layout() {
        // "opensource" -> "นยำืหนีพแำ" (splits into open + source),
        // "dictionary" -> "กรแะรนืฟพั" (a single dictionary word).
        assert_eq!(analyze("นยำืหนีพแำ", 2).unwrap().corrected, "opensource");
        assert_eq!(analyze("กรแะรนืฟพั", 2).unwrap().corrected, "dictionary");
    }

    #[test]
    fn leaves_valid_thai_alone() {
        assert_eq!(analyze("สวัสดี", 2), None);
    }

    #[test]
    fn leaves_real_english_alone() {
        assert_eq!(analyze("hello", 2), None);
        assert_eq!(analyze("world", 2), None);
        assert_eq!(analyze("about", 2), None);
    }

    #[test]
    fn ignores_too_short() {
        assert_eq!(analyze("a", 2), None);
    }
}
