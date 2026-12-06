//! Convert Hindi text between the legacy **Kruti Dev** font encoding and **Unicode** Devanagari.
//!
//! Kruti Dev is a family of Hindi fonts from the typewriter era. Text typed for it is stored as
//! plain Latin-range characters that only *look* like Hindi while the font is installed; without
//! the font you see `Hkkjr ljdkj` instead of `भारत सरकार`. A lot of Hindi still lives in this form:
//! government and court documents, old Word and PageMaker files, text pulled out of PDFs. And many
//! Indian typing tests and offices still ask for it, so the other direction is needed too.
//!
//! ```
//! // Kruti Dev -> Unicode
//! assert_eq!(krutidev::to_unicode("Hkkjr ljdkj"), "भारत सरकार");
//! assert_eq!(krutidev::to_unicode("ç/kkuea=h dk;kZy;"), "प्रधानमंत्री कार्यालय");
//!
//! // Unicode -> Kruti Dev
//! assert_eq!(krutidev::to_krutidev("हिंदी"), "fganh");
//!
//! // Is this text Kruti Dev that still needs converting?
//! assert!(krutidev::looks_like_krutidev("vkidk Lokxr gS"));
//! ```
//!
//! # What it handles
//!
//! * The two signs that sit on the "wrong" side in Kruti Dev: the short-i sign (typed before its
//!   consonant) and the reph (typed after its syllable).
//! * Half letters, nukta letters (ज़ ड़ ढ़ ...), and ready-made conjunct glyphs (क्ष त्र ज्ञ श्र द्ध द्य ...).
//! * Devanagari digits, danda, quotes and the punctuation keys that Kruti Dev moves around.
//! * Output of [`to_unicode`] is in Unicode NFC for Devanagari.
//!
//! # Limits (please read)
//!
//! * The encoding is **Kruti Dev 010** and fonts with the same layout. Other legacy Hindi fonts
//!   (Chanakya, Shusha, and so on) use different codes and are not supported.
//! * One Hindi spelling can often be typed in several ways in Kruti Dev. [`to_krutidev`] picks one
//!   common spelling, so `to_krutidev(to_unicode(x))` may differ from `x` while showing the same
//!   glyphs. The other round trip, Unicode -> Kruti Dev -> Unicode, is what the tests guard.
//! * Characters the font has no glyph for (Latin letters, emoji) pass through unchanged. Convert
//!   only the Hindi parts of mixed-language text.
//! * [`looks_like_krutidev`] is a heuristic.
//!
//! # No dependencies
//!
//! The crate uses only the standard library and contains no `unsafe` code.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

mod detect;
mod engine;
mod tables;
mod to_krutidev;
mod to_unicode;

pub use detect::looks_like_krutidev;
pub use to_krutidev::to_krutidev;
pub use to_unicode::to_unicode;
