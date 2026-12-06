//! Shared pieces: the longest-match tokenizer, the two lookup tables and a small
//! Devanagari-only NFC step (so the crate needs no dependencies).

use std::collections::HashMap;
use std::sync::OnceLock;

use crate::tables::{HAL, NUKTA, PAIRS, PRE_I, PRE_IM, PRE_RI, PRE_RIM, U2K_EXTRA};

/// A longest-match replacement table.
pub(crate) struct Table {
    map: HashMap<Vec<char>, Vec<char>>,
    max: usize,
}

impl Table {
    fn new() -> Self {
        Table {
            map: HashMap::new(),
            max: 1,
        }
    }

    /// Later inserts win, exactly like the reference implementation.
    fn insert(&mut self, from: &str, to: &str) {
        let key: Vec<char> = from.chars().collect();
        self.max = self.max.max(key.len());
        self.map.insert(key, to.chars().collect());
    }

    /// Replace every longest match; characters with no match are copied as they are.
    pub(crate) fn tokenize(&self, s: &[char], out: &mut Vec<char>) {
        let n = s.len();
        let mut i = 0;
        while i < n {
            let mut hit = false;
            let mut len = self.max.min(n - i);
            while len > 0 {
                if let Some(to) = self.map.get(&s[i..i + len]) {
                    out.extend_from_slice(to);
                    i += len;
                    hit = true;
                    break;
                }
                len -= 1;
            }
            if !hit {
                out.push(s[i]);
                i += 1;
            }
        }
    }
}

/// Kruti Dev -> Unicode pieces.
pub(crate) fn k2u() -> &'static Table {
    static T: OnceLock<Table> = OnceLock::new();
    T.get_or_init(|| {
        let mut t = Table::new();
        for (kd, uni) in PAIRS {
            t.insert(kd, uni);
        }
        t
    })
}

/// Unicode -> Kruti Dev pieces.
pub(crate) fn u2k() -> &'static Table {
    static T: OnceLock<Table> = OnceLock::new();
    T.get_or_init(|| {
        let mut t = Table::new();
        // consonant + ्र (rakar): full glyph + z, unless a ready-made glyph exists (added later, so it wins)
        let mut full: HashMap<char, &str> = HashMap::new();
        for (kd, uni) in PAIRS {
            let mut it = uni.chars();
            if let (Some(c), None) = (it.next(), it.next()) {
                if is_cons(Some(c)) {
                    full.insert(c, kd);
                }
            }
        }
        for (c, kd) in &full {
            t.insert(&format!("{c}\u{94D}\u{930}"), &format!("{kd}z"));
        }
        // the four "typed before the letter" markers are handled by the reordering code, not the table
        let pre = [PRE_I, PRE_IM, PRE_RI, PRE_RIM];
        for (kd, uni) in PAIRS {
            let mut it = uni.chars();
            let is_pre = matches!((it.next(), it.next()), (Some(c), None) if pre.contains(&c));
            if !is_pre {
                t.insert(uni, kd);
            }
        }
        for (kd, uni) in U2K_EXTRA {
            t.insert(uni, kd);
        }
        t
    })
}

/// A Devanagari consonant, क to ह.
pub(crate) fn is_cons(c: Option<char>) -> bool {
    matches!(c, Some('\u{915}'..='\u{939}'))
}

/// Index with a signed position; out of range gives `None` (like `s[i]` on a JavaScript string).
pub(crate) fn at(v: &[char], i: isize) -> Option<char> {
    if i < 0 {
        None
    } else {
        v.get(i as usize).copied()
    }
}

/// Replace every non-overlapping `from` with `to`, left to right.
pub(crate) fn replace_seq(v: &[char], from: &[char], to: &[char]) -> Vec<char> {
    let mut out = Vec::with_capacity(v.len());
    let mut i = 0;
    while i < v.len() {
        if v[i..].starts_with(from) {
            out.extend_from_slice(to);
            i += from.len();
        } else {
            out.push(v[i]);
            i += 1;
        }
    }
    out
}

/// Swap every pair "first, second" where `first(a)` and `second(b)` hold (non-overlapping, left to right).
pub(crate) fn swap_pairs(
    v: &mut [char],
    first: impl Fn(char) -> bool,
    second: impl Fn(char) -> bool,
) {
    let mut i = 0;
    while i + 1 < v.len() {
        if first(v[i]) && second(v[i + 1]) {
            v.swap(i, i + 1);
            i += 2;
        } else {
            i += 1;
        }
    }
}

/// Whitespace as JavaScript's `\s` sees it (the reference implementation is JavaScript).
pub(crate) fn is_space(c: char) -> bool {
    (c.is_whitespace() && c != '\u{85}') || c == '\u{FEFF}'
}

/// Canonical decomposition of the Devanagari letters that have one.
fn decompose(c: char) -> Option<char> {
    Some(match c {
        '\u{958}' => '\u{915}',
        '\u{959}' => '\u{916}',
        '\u{95A}' => '\u{917}',
        '\u{95B}' => '\u{91C}',
        '\u{95C}' => '\u{921}',
        '\u{95D}' => '\u{922}',
        '\u{95E}' => '\u{92B}',
        '\u{95F}' => '\u{92F}',
        '\u{929}' => '\u{928}',
        '\u{931}' => '\u{930}',
        '\u{934}' => '\u{933}',
        _ => return None,
    })
}

/// Canonical combining class of the Devanagari marks that have one.
fn ccc(c: char) -> u8 {
    match c {
        NUKTA => 7,
        HAL => 9,
        '\u{951}' | '\u{953}' | '\u{954}' => 230,
        '\u{952}' => 220,
        _ => 0,
    }
}

/// Split the eleven precomposed nukta letters into letter + nukta (क़ U+0958 -> क + ़ ...).
pub(crate) fn decompose_nukta(v: &[char]) -> Vec<char> {
    let mut out = Vec::with_capacity(v.len() + 4);
    for &c in v {
        match decompose(c) {
            Some(base) => {
                out.push(base);
                out.push(NUKTA);
            }
            None => out.push(c),
        }
    }
    out
}

/// Unicode NFC, limited to the Devanagari block. Other characters pass through unchanged.
///
/// In NFC, U+0958-U+095F are always written as letter + nukta, while ऩ ऱ ऴ are single
/// characters, and a nukta comes before a halant.
pub(crate) fn nfc_devanagari(v: &[char]) -> Vec<char> {
    let mut d = decompose_nukta(v);
    // canonical ordering: stable sort of each run of marks by combining class
    let mut i = 0;
    while i < d.len() {
        if ccc(d[i]) == 0 {
            i += 1;
            continue;
        }
        let mut j = i;
        while j < d.len() && ccc(d[j]) != 0 {
            j += 1;
        }
        d[i..j].sort_by_key(|&c| ccc(c));
        i = j;
    }
    // composition: only न ऱ ळ + nukta compose
    let mut out = Vec::with_capacity(d.len());
    let mut i = 0;
    while i < d.len() {
        let composed = match (d[i], d.get(i + 1)) {
            ('\u{928}', Some(&NUKTA)) => Some('\u{929}'),
            ('\u{930}', Some(&NUKTA)) => Some('\u{931}'),
            ('\u{933}', Some(&NUKTA)) => Some('\u{934}'),
            _ => None,
        };
        match composed {
            Some(c) => {
                out.push(c);
                i += 2;
            }
            None => {
                out.push(d[i]);
                i += 1;
            }
        }
    }
    out
}
