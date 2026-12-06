# krutidev

Convert Hindi text between the legacy **Kruti Dev** font encoding and **Unicode** Devanagari, in both directions. A Rust library and a small command-line tool, with no dependencies.

```text
Hkkjr ljdkj        <->   भारत सरकार
fo|kFkhZ            <->   विद्यार्थी
ç/kkuea=h dk;kZy;   <->   प्रधानमंत्री कार्यालय
```

## Why this exists

Kruti Dev is a family of Hindi fonts from the typewriter era. Text typed for it is stored as ordinary Latin-range characters, and it only looks like Hindi while the font is installed. Open the same text anywhere else and you get `Hkkjr ljdkj`.

A great deal of Hindi is still kept this way: government and court documents, old Word and PageMaker files, and text extracted from PDFs. Search, databases, translation tools and language models all need it as real Unicode first.

The other direction matters too. Many Indian typing tests, offices and print shops still ask for Kruti Dev, so Unicode text has to be turned back into it.

## Use it as a library

```toml
[dependencies]
krutidev = "0.1"
```

```rust
// Kruti Dev -> Unicode
assert_eq!(krutidev::to_unicode("Hkkjr ljdkj"), "भारत सरकार");

// Unicode -> Kruti Dev
assert_eq!(krutidev::to_krutidev("हिंदी"), "fganh");

// Does this text still need converting?
if krutidev::looks_like_krutidev("vkidk Lokxr gS") {
    println!("{}", krutidev::to_unicode("vkidk Lokxr gS")); // आपका स्वागत है
}
```

The whole API is three functions:

| Function | What it does |
|---|---|
| `to_unicode(&str) -> String` | Kruti Dev text to Unicode Devanagari (NFC) |
| `to_krutidev(&str) -> String` | Unicode Devanagari to Kruti Dev text |
| `looks_like_krutidev(&str) -> bool` | A heuristic: is this Kruti Dev text that still needs `to_unicode`? |

## Use it from the command line

```sh
cargo install krutidev
```

```sh
echo 'Hkkjr ljdkj' | krutidev to-unicode          # भारत सरकार
krutidev to-krutidev letter.txt -o letter-kd.txt   # Unicode file -> Kruti Dev file
krutidev detect export.txt                         # prints "krutidev" or "other"; exit code 0 or 1
```

Files are read as UTF-8. With no file name (or `-`) the tool reads standard input.

## What it handles

- The two signs that Kruti Dev keeps on the "wrong" side of the letter: the short-i sign `ि`, typed before its consonant, and the reph (`र्` on top), typed after its syllable. Both are moved to their Unicode positions and back.
- Half letters, nukta letters (ज़ ड़ ढ़ ख़ and so on), and the ready-made conjunct glyphs (क्ष त्र ज्ञ श्र द्ध द्य द्व ट्ट and more).
- Devanagari digits, danda, quotes, and the punctuation keys that Kruti Dev moves around.
- Curly quotes that word processors insert in place of the `'` and `"` keys.
- Precomposed nukta letters and zero-width joiners in Unicode input.
- Marathi typed in Kruti Dev: ळ, ऑ / ॅ and the "eyelash" र in both of its Unicode spellings (ऱ् and र् + zero-width joiner).

## Limits

Please read these before you rely on it.

- **Kruti Dev 010 layout only.** Other legacy Hindi fonts, such as Chanakya or Shusha, use different codes and are not supported.
- **One spelling out.** The same Hindi word can often be typed several ways in Kruti Dev. `to_krutidev` picks one common spelling, so converting Kruti Dev to Unicode and back can give different keystrokes that draw the same glyphs. Unicode to Kruti Dev and back to Unicode is the round trip the tests guard.
- **Mixed-language text.** Latin letters pass through unchanged, and in a Kruti Dev font they show as Hindi glyphs. Convert only the Hindi parts of a mixed document.
- **The detector is a heuristic.** It needs at least four letters and can misjudge short or unusual text. Let a person confirm when the answer matters.
- **Rare glyphs.** The table covers the glyphs used in everyday Hindi. If a word converts wrongly, please open an issue with the word in both forms.

## How it is tested

- 57 hand-checked words and phrases, in both directions, covering the short-i sign, reph, half letters, nukta and conjuncts.
- 24 everyday Marathi words must survive Unicode to Kruti Dev to Unicode unchanged.
- Six full Hindi passages (about 6,700 characters) must survive Unicode to Kruti Dev to Unicode unchanged.
- A differential test of 12,500 cases (random Kruti Dev strings, random Devanagari, shuffled real sentences) against the JavaScript implementation that runs the browser converter linked below. The fixtures are in the git repository under `tests/fixtures/`.
- Edge cases: empty input, lone signs, emoji, a 1.5 MB single line (the converter runs in linear time).
- CI runs on Linux, macOS and Windows, and on Rust 1.70, the minimum supported version.

Speed, measured once on an Apple Silicon laptop with the release build: a 10 MB Unicode Hindi file converts to Kruti Dev in about 0.2 seconds, and back in about 0.2 seconds.

## Try it in the browser

The same converter runs as a free web page, on your device, with nothing uploaded:
[Kruti Dev ⇄ Unicode converter](https://shivamkole1969.github.io/aavedan-saathi/krutidev-unicode-converter/) (part of Aavedan Saathi, free tools for Indian exam and job forms).

## Safety and dependencies

No dependencies beyond the Rust standard library, and `#![forbid(unsafe_code)]`.

## Notes

"Kruti Dev" is the name of a font family and belongs to its owner. This project is independent and is not affiliated with or endorsed by the font's maker. The crate contains no font files, only a character mapping written for this project.

## Licence

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or [MIT licence](LICENSE-MIT), at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in this crate by you, as defined in the Apache-2.0 licence, shall be dual licensed as above, without any additional terms or conditions.
