//! "Is this Kruti Dev text?" heuristic.

use crate::engine::is_space;

fn is_vowel(c: char) -> bool {
    matches!(c, 'a' | 'e' | 'i' | 'o' | 'u' | 'A' | 'E' | 'I' | 'O' | 'U')
}

/// Does one word have a Kruti Dev shape? `None` when the word has no letters.
fn word_shape(word: &str) -> Option<bool> {
    let w: Vec<char> = word
        .trim_matches(|c: char| !c.is_ascii_alphabetic())
        .chars()
        .collect();
    if w.is_empty() {
        return None;
    }
    // a capital right after a small letter (gSa, xbZA)
    let mid_capital = w
        .windows(2)
        .any(|p| p[0].is_ascii_lowercase() && p[1].is_ascii_uppercase());
    // a mark between two letters (cM+k, d`i;k)
    let mid_mark = w.windows(3).any(|p| {
        p[0].is_ascii_alphabetic()
            && matches!(
                p[1],
                '+' | ';' | '|' | '{' | '}' | '[' | ']' | '`' | '~' | ','
            )
            && p[2].is_ascii_alphabetic()
    });
    // no vowel letter at all (Hkkjr, ljdkj)
    let no_vowel = !w.iter().any(|&c| is_vowel(c) || c == 'y' || c == 'Y');
    Some(mid_capital || mid_mark || no_vowel)
}

/// Guess whether text is Kruti Dev encoded Hindi that still needs [`to_unicode`](crate::to_unicode).
///
/// Useful when text comes out of an old document or a PDF as "gibberish" Latin letters. The check
/// is a heuristic, not a proof: it looks for words with no vowel letter, a capital or a mark in the
/// middle of a word, and many `k`s (the ा sign). It needs at least four letters, and it always
/// answers `false` for text that already contains Devanagari.
///
/// Short or unusual text can be misjudged, so let a person confirm when the answer matters.
///
/// ```
/// assert!(krutidev::looks_like_krutidev("Hkkjr ljdkj dh ;kstuk,a"));
/// assert!(!krutidev::looks_like_krutidev("The quick brown fox jumps over the lazy dog"));
/// assert!(!krutidev::looks_like_krutidev("भारत सरकार"));
/// ```
pub fn looks_like_krutidev(text: &str) -> bool {
    if text.chars().any(|c| ('\u{900}'..='\u{97F}').contains(&c)) {
        return false;
    }
    let letters = text.chars().filter(char::is_ascii_alphabetic).count();
    if letters < 4 {
        return false;
    }
    let shapes: Vec<bool> = text.split(is_space).filter_map(word_shape).collect();
    if shapes.is_empty() {
        return false;
    }
    let letters = letters as f64;
    let shape = shapes.iter().filter(|&&b| b).count() as f64 / shapes.len() as f64;
    let k = text.chars().filter(|&c| c == 'k').count() as f64 / letters;
    let v = text.chars().filter(|&c| is_vowel(c)).count() as f64 / letters;
    shape >= 0.5 || (k >= 0.1 && v < 0.3) || (shape >= 0.34 && k >= 0.07)
}
