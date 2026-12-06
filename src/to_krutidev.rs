//! Unicode -> Kruti Dev.

use crate::engine::{at, decompose_nukta, is_cons, is_space, nfc_devanagari, replace_seq, u2k};
use crate::tables::{HAL, NUKTA, PRE_I, REPH};

const I: char = '\u{93F}'; // ि
const RA: char = '\u{930}'; // र

/// Vowel signs that stay with their consonant when a reph moves behind the syllable.
fn is_vowel_sign(c: Option<char>) -> bool {
    matches!(
        c,
        Some(
            '\u{93E}'
                ..='\u{943}'
                    | '\u{947}'
                    | '\u{948}'
                    | '\u{94B}'
                    | '\u{94C}'
                    | '\u{945}'
                    | '\u{949}'
        )
    )
}

/// Convert Unicode Devanagari into the text a Kruti Dev font needs.
///
/// The result only looks like Hindi when it is shown in a Kruti Dev font (Kruti Dev 010 and the
/// fonts that share its layout). Many Indian typing tests, court and government offices and print
/// shops still ask for it.
///
/// * The short-i sign is written before its consonant cluster and the reph after its syllable, the
///   way a typist enters them.
/// * Precomposed nukta letters (क़ ... य़) are accepted; zero-width joiners are dropped, except that
///   र् + zero-width joiner (the Marathi eyelash र) is read as ऱ्.
/// * Straight quotes become curly quotes, because the font has no straight ones.
/// * ASCII digits stay ASCII; Devanagari digits use the font's own digit glyphs.
/// * Latin letters in the input are left as they are, so they will show as Hindi glyphs in the font.
///   Convert only the Hindi parts of mixed text.
///
/// ```
/// assert_eq!(krutidev::to_krutidev("भारत सरकार"), "Hkkjr ljdkj");
/// assert_eq!(krutidev::to_krutidev("धर्म"), "/keZ");
/// ```
pub fn to_krutidev(unicode: &str) -> String {
    let input: Vec<char> = unicode.chars().collect();
    // Marathi "eyelash" र has two spellings: ऱ् and र् + zero-width joiner. Read the second as the first.
    let s = replace_seq(
        &nfc_devanagari(&input),
        &[RA, HAL, '\u{200D}'],
        &['\u{931}', HAL],
    );
    let s: Vec<char> = s
        .into_iter()
        .filter(|&c| c != '\u{200C}' && c != '\u{200D}')
        .collect();
    let s = decompose_nukta(&s);
    let s = move_reph(&s);
    let s = move_short_i(&s);
    let s = curl_quotes(&s);

    let mut out = Vec::with_capacity(s.len() + 8);
    u2k().tokenize(&s, &mut out);
    out.into_iter().collect()
}

/// Reph: र् + consonant cluster -> cluster (+ vowel signs) + reph marker.
fn move_reph(s: &[char]) -> Vec<char> {
    let mut out: Vec<char> = Vec::with_capacity(s.len());
    let mut i = 0usize;
    while i < s.len() {
        let ii = i as isize;
        let starts_reph = s[i] == RA
            && at(s, ii + 1) == Some(HAL)
            && is_cons(at(s, ii + 2))
            && out.last() != Some(&HAL);
        if !starts_reph {
            out.push(s[i]);
            i += 1;
            continue;
        }
        let mut j = ii + 3;
        if at(s, j) == Some(NUKTA) {
            j += 1;
        }
        while at(s, j) == Some(HAL) && is_cons(at(s, j + 1)) {
            j += 2;
            if at(s, j) == Some(NUKTA) {
                j += 1;
            }
        }
        while is_vowel_sign(at(s, j)) {
            j += 1;
        }
        let j = j as usize;
        out.extend_from_slice(&s[i + 2..j]);
        out.push(REPH);
        i = j;
    }
    out
}

/// Short-i: move it before its consonant cluster.
fn move_short_i(s: &[char]) -> Vec<char> {
    let mut out: Vec<char> = Vec::with_capacity(s.len());
    for &c in s {
        if c != I {
            out.push(c);
            continue;
        }
        let mut k = out.len() as isize - 1;
        if at(&out, k) == Some(NUKTA) {
            k -= 1;
        }
        if !is_cons(at(&out, k)) {
            out.push(PRE_I);
            continue;
        }
        let mut start = k;
        loop {
            if at(&out, start - 1) != Some(HAL) {
                break;
            }
            let mut t = start - 2;
            if at(&out, t) == Some(NUKTA) {
                t -= 1;
            }
            if is_cons(at(&out, t)) {
                start = t;
                continue;
            }
            break;
        }
        out.insert(start as usize, PRE_I);
    }
    out
}

/// Straight quotes: the font has no straight quote glyph, so use the curly ones.
fn curl_quotes(s: &[char]) -> Vec<char> {
    let opens = |i: usize| i == 0 || is_space(s[i - 1]) || matches!(s[i - 1], '(' | '[' | '{');
    s.iter()
        .enumerate()
        .map(|(i, &c)| match c {
            '"' if opens(i) => '\u{201C}',
            '"' => '\u{201D}',
            '\'' if opens(i) => '\u{2018}',
            '\'' => '\u{2019}',
            c => c,
        })
        .collect()
}
