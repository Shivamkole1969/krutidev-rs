//! Kruti Dev -> Unicode.

use crate::engine::{at, is_cons, k2u, nfc_devanagari, replace_seq, swap_pairs};
use crate::tables::{HAL, NUKTA, PRE_I, PRE_IM, PRE_RI, PRE_RIM, REPH};

const AA: char = '\u{93E}'; // ा
const I: char = '\u{93F}'; // ि
const ANUSVARA: char = '\u{902}'; // ं
const RA: char = '\u{930}'; // र

/// Vowel signs, anusvara, chandrabindu and nukta: everything that can sit between a consonant and its reph.
fn is_sign(c: char) -> bool {
    matches!(
        c,
        '\u{93E}'
            ..='\u{944}'
                | '\u{947}'
                | '\u{948}'
                | '\u{94B}'
                | '\u{94C}'
                | '\u{945}'
                | '\u{949}'
                | '\u{902}'
                | '\u{901}'
                | NUKTA
    )
}

/// What a "typed before the letter" marker becomes: (text before the cluster, text after it).
fn pre(c: char) -> Option<(&'static [char], &'static [char])> {
    match c {
        PRE_I => Some((&[], &[I])),
        PRE_IM => Some((&[], &[I, ANUSVARA])),
        PRE_RI => Some((&[RA, HAL], &[I])),
        PRE_RIM => Some((&[RA, HAL], &[I, ANUSVARA])),
        _ => None,
    }
}

/// Convert text typed for a Kruti Dev font into Unicode Devanagari.
///
/// Kruti Dev text is plain Latin-range characters that the font draws as Hindi letters, so it looks
/// like `Hkkjr ljdkj` when the font is missing. This returns the real text: `भारत सरकार`.
///
/// * The short-i sign (typed before its consonant) and the reph (typed after its syllable) are moved
///   to their Unicode positions.
/// * Half letters, nukta letters and the ready-made conjunct glyphs (क्ष, त्र, ज्ञ, श्र, द्ध ...) are handled.
/// * ASCII digits and anything the font has no glyph for pass through unchanged.
/// * Curly quotes that word processors insert for the `'` and `"` keys are read as those keys.
/// * The result is in Unicode NFC for Devanagari.
///
/// ```
/// assert_eq!(krutidev::to_unicode("Hkkjr ljdkj"), "भारत सरकार");
/// assert_eq!(krutidev::to_unicode("fo|kFkhZ"), "विद्यार्थी");
/// ```
pub fn to_unicode(krutidev: &str) -> String {
    // Word turns the ' and " keys into curly quotes; read them the way the font draws them.
    let input: Vec<char> = krutidev
        .chars()
        .map(|c| match c {
            '\u{2018}' | '\u{2019}' => '"',
            '\u{201C}' | '\u{201D}' => '\'',
            c => c,
        })
        .collect();

    let mut s = Vec::with_capacity(input.len() + 8);
    k2u().tokenize(&input, &mut s);

    let s = replace_seq(&s, &[HAL, NUKTA], &[NUKTA, HAL]); // ज़् is nukta, then halant
    let s = replace_seq(&s, &[HAL, AA], &[]); // half letter + ा = full letter (Dk, Rk ...)
    let s = replace_seq(&s, &[NUKTA, HAL, AA], &[NUKTA]);

    let s = move_short_i(&s);
    let mut s = move_reph(&s);

    for (a, b, to) in [
        ('\u{93E}', '\u{947}', '\u{94B}'), // ा + े = ो
        ('\u{93E}', '\u{948}', '\u{94C}'), // ा + ै = ौ
        ('\u{905}', '\u{93E}', '\u{906}'), // अ + ा = आ
        ('\u{906}', '\u{947}', '\u{913}'), // आ + े = ओ
        ('\u{906}', '\u{948}', '\u{914}'), // आ + ै = औ
        ('\u{905}', '\u{94B}', '\u{913}'), // अ + ो = ओ
        ('\u{905}', '\u{94C}', '\u{914}'), // अ + ौ = औ
        ('\u{90F}', '\u{947}', '\u{910}'), // ए + े = ऐ
    ] {
        s = replace_seq(&s, &[a, b], &[to]);
    }
    // anusvara / chandrabindu typed before a vowel sign belongs after it
    swap_pairs(
        &mut s,
        |c| matches!(c, '\u{902}' | '\u{901}'),
        |c| {
            matches!(
                c,
                '\u{93E}'
                    ..='\u{943}'
                        | '\u{947}'
                        | '\u{948}'
                        | '\u{94B}'
                        | '\u{94C}'
                        | '\u{945}'
                        | '\u{949}'
            )
        },
    );
    // nukta typed after a vowel sign belongs before it
    swap_pairs(
        &mut s,
        |c| {
            matches!(
                c,
                '\u{93E}'..='\u{943}' | '\u{947}' | '\u{948}' | '\u{94B}' | '\u{94C}'
            )
        },
        |c| c == NUKTA,
    );

    nfc_devanagari(&s).into_iter().collect()
}

/// Short-i: from before the consonant cluster to after it.
fn move_short_i(s: &[char]) -> Vec<char> {
    let mut out = Vec::with_capacity(s.len() + 8);
    let mut i = 0usize;
    while i < s.len() {
        let Some((before, after)) = pre(s[i]) else {
            out.push(s[i]);
            i += 1;
            continue;
        };
        let mut j = i as isize + 1;
        if is_cons(at(s, j)) {
            loop {
                j += 1;
                if at(s, j) == Some(NUKTA) {
                    j += 1;
                }
                if at(s, j) == Some(HAL) && is_cons(at(s, j + 1)) {
                    j += 1;
                    continue;
                }
                break;
            }
            let j = (j as usize).min(s.len());
            out.extend_from_slice(before);
            out.extend_from_slice(&s[i + 1..j]);
            out.extend_from_slice(after);
            i = j;
        } else {
            out.extend_from_slice(before);
            out.extend_from_slice(after);
            i += 1;
        }
    }
    out
}

/// Reph: from after the syllable to before its consonant cluster.
fn move_reph(s: &[char]) -> Vec<char> {
    let mut out: Vec<char> = Vec::with_capacity(s.len() + 8);
    for &c in s {
        if c != REPH {
            out.push(c);
            continue;
        }
        let mut k = out.len() as isize - 1;
        while k >= 0 && is_sign(out[k as usize]) {
            k -= 1;
        }
        if is_cons(at(&out, k)) {
            let mut start = k;
            loop {
                if at(&out, start - 1) != Some(HAL) {
                    break;
                }
                let mut t = start - 2;
                if at(&out, t) == Some(NUKTA) {
                    t -= 1;
                }
                // a leading र् is itself a reph, never part of the next cluster
                if is_cons(at(&out, t)) && at(&out, t) != Some(RA) {
                    start = t;
                    continue;
                }
                break;
            }
            let start = start as usize;
            out.splice(start..start, [RA, HAL]);
        } else {
            out.push(RA);
            out.push(HAL);
        }
    }
    out
}
