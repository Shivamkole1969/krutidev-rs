//! Hand-checked words: the short-i sign, reph, half letters, nukta, क्ष/त्र/ज्ञ/श्र, digits, punctuation.

use krutidev::{looks_like_krutidev, to_krutidev, to_unicode};

/// (Kruti Dev as typists type it, Unicode)
const K2U: &[(&str, &str)] = &[
    ("Hkkjr ljdkj", "भारत सरकार"),
    ("fganh", "हिंदी"),
    ("fgUnh", "हिन्दी"),
    ("—i;k", "कृपया"),
    ("d`i;k", "कृपया"),
    ("iz/kkuea=h", "प्रधानमंत्री"),
    ("ç/kkuea=h", "प्रधानमंत्री"),
    ("fo|kFkhZ", "विद्यार्थी"),
    ("dk;kZy;", "कार्यालय"),
    ("/keZ", "धर्म"),
    ("{ks=", "क्षेत्र"),
    ("Jh", "श्री"),
    ("Kku", "ज्ञान"),
    ("ijh{kk", "परीक्षा"),
    ("fLFkfr", "स्थिति"),
    ("LfFkfr", "स्थिति"),
    ("dhfrZ", "कीर्ति"),
    ("vk'khokZn", "आशीर्वाद"),
    ("mÙkj", "उत्तर"),
    ("'kq)", "शुद्ध"),
    ("cM+k", "बड़ा"),
    ("i<+kbZ", "पढ़ाई"),
    ("t+:jh", "ज़रूरी"),
    ("gSa", "हैं"),
    ("esa", "में"),
    ("fd", "कि"),
    ("–f\"V", "दृष्टि"),
    ("jk\"Vª", "राष्ट्र"),
    ("eq[;ea=h", "मुख्यमंत्री"),
    ("mís';", "उद्देश्य"),
    ("egRoiw.kZ", "महत्वपूर्ण"),
    ("v‚fQl", "ऑफिस"),
    ("ƒ„… 2026", "१२३ 2026"),
    ("ge ;gk¡ gSaA", "हम यहाँ हैं।"),
    ("dk;ksZa", "कार्यों"),
    ("/keks±", "धर्मों"),
    ("nhik", "दीपा"),
    ("fç;", "प्रिय"),
    ("fxzy", "ग्रिल"),
    ("nq%[k", "दुःख"),
    ("f'k{kk", "शिक्षा"),
    ("vkSj", "और"),
    ("vks", "ओ"),
    (",s", "ऐ"),
    ("bZ", "ई"),
    ("_f\"k", "ऋषि"),
    ("nsÜk", "देश"),
    ("T+;knk", "ज़्यादा"),
    ("[+kcj", "ख़बर"),
    ("lw;Z", "सूर्य"),
    ("vFkZ", "अर्थ"),
    ("drZO;", "कर्तव्य"),
    ("dÙkZO;", "कर्त्तव्य"),
    ("iwoZ", "पूर्व"),
    ("xHkZ", "गर्भ"),
    ("l=", "सत्र"),
    ("Hkz\"V", "भ्रष्ट"),
];

/// Unicode -> exact Kruti Dev, for spellings where only one form is natural.
const U2K: &[(&str, &str)] = &[
    ("भारत सरकार", "Hkkjr ljdkj"),
    ("हिंदी", "fganh"),
    ("धर्म", "/keZ"),
    ("कीर्ति", "dhfrZ"),
    ("स्थिति", "fLFkfr"),
    ("परीक्षा", "ijh{kk"),
    ("शिक्षा", "f'k{kk"),
    ("प्रिय", "fç;"),
    ("कार्य", "dk;Z"),
    ("उत्तर", "mÙkj"),
    ("बड़ा", "cM+k"),
    ("ख़बर", "[+kcj"),
    ("हम यहाँ हैं।", "ge ;gk¡ gSaA"),
    ("१२३ 2026", "ƒ„… 2026"),
    ("भ्रष्ट", "Hkz\"V"),
];

#[test]
fn kruti_dev_to_unicode() {
    for (kd, uni) in K2U {
        assert_eq!(to_unicode(kd), *uni, "to_unicode({kd:?})");
    }
}

#[test]
fn unicode_to_kruti_dev() {
    for (uni, kd) in U2K {
        assert_eq!(to_krutidev(uni), *kd, "to_krutidev({uni:?})");
    }
}

#[test]
fn every_word_survives_the_round_trip() {
    for (_, uni) in K2U {
        assert_eq!(to_unicode(&to_krutidev(uni)), *uni, "round trip of {uni:?}");
    }
}

#[test]
fn whole_passages_survive_the_round_trip() {
    let passages = include_str!("fixtures/passages_hi.txt");
    let mut count = 0;
    for line in passages.lines().filter(|l| !l.trim().is_empty()) {
        let kd = to_krutidev(line);
        assert!(
            !kd.chars().any(|c| ('\u{900}'..='\u{97F}').contains(&c)),
            "Devanagari left in Kruti Dev output: {kd}"
        );
        assert!(
            !kd.chars().any(|c| ('\u{E000}'..='\u{F8FF}').contains(&c)),
            "internal marker leaked: {kd}"
        );
        assert_eq!(to_unicode(&kd), line, "round trip of a passage");
        count += 1;
    }
    assert_eq!(count, 6);
}

#[test]
fn precomposed_nukta_letters_and_joiners_are_accepted() {
    // U+095B (ज़ as one character) and letter + nukta give the same Kruti Dev
    assert_eq!(
        to_krutidev("\u{95B}\u{930}\u{942}\u{930}\u{940}"),
        to_krutidev("ज़रूरी")
    );
    // zero-width joiner / non-joiner are dropped
    assert_eq!(to_krutidev("क्\u{200D}ष"), to_krutidev("क्ष"));
    // to_unicode output is NFC: nukta letters are letter + nukta, nukta before halant
    assert_eq!(to_unicode("T+;knk"), "ज\u{93C}\u{94D}यादा");
}

#[test]
fn marathi_words_survive_the_round_trip() {
    // Marathi typed in Kruti Dev uses the same font: ळ, the eyelash र (ऱ्ह, ऱ्य) and ऑ / ॅ.
    for word in [
        "मराठी",
        "महाराष्ट्र",
        "शाळा",
        "बाळ",
        "कळवा",
        "ऑफिस",
        "कऱ्हाड",
        "दऱ्या",
        "ज्ञानेश्वर",
        "पुणे",
        "मुंबई",
        "आणि",
        "विद्यार्थ्यांना",
        "कार्यालय",
        "सूचना",
        "ग्रामपंचायत",
        "तऱ्हा",
        "सर्वांना",
        "होळी",
        "डॉक्टर",
        "लॅपटॉप",
        "जिल्हा परिषद",
        "तहसीलदार",
        "प्रमाणपत्र",
    ] {
        assert_eq!(to_unicode(&to_krutidev(word)), word, "{word}");
    }
}

#[test]
fn eyelash_ra_with_a_joiner_is_read_as_rra() {
    // र् + zero-width joiner is the other spelling of ऱ्
    assert_eq!(to_krutidev("दर\u{94D}\u{200D}या"), to_krutidev("दऱ्या"));
    assert_eq!(to_unicode(&to_krutidev("कर\u{94D}\u{200D}हाड")), "कऱ्हाड");
    // a plain reph is unchanged
    assert_eq!(to_krutidev("धर्म"), "/keZ");
}

#[test]
fn text_without_glyphs_passes_through() {
    assert_eq!(to_unicode(""), "");
    assert_eq!(to_krutidev(""), "");
    assert_eq!(to_unicode("2026 😀\n"), "2026 😀\n");
    assert_eq!(to_krutidev("2026 😀\n"), "2026 😀\n");
    // a lone reph or short-i sign must not panic or leak a marker
    for odd in ["Z", "f", "fZ", "Zf", "ZZZ", "fff", "्", "ि", "र्", "र्ि", "़़्"]
    {
        let a = to_unicode(odd);
        let b = to_krutidev(odd);
        assert!(
            !a.chars()
                .chain(b.chars())
                .any(|c| ('\u{E000}'..='\u{F8FF}').contains(&c)),
            "marker leaked for {odd:?}"
        );
    }
}

#[test]
fn quotes() {
    // the font has no straight quotes, so they become curly ones and come back as curly ones
    assert_eq!(to_unicode(&to_krutidev("उसने कहा \"हाँ\"")), "उसने कहा “हाँ”");
    // Word's curly quotes in Kruti Dev text are the ' and " keys: श् and ष्
    assert_eq!(to_unicode("\u{201C}kq)"), "शुद्ध");
}

#[test]
fn detector() {
    for kd in [
        "Hkkjr ljdkj dh ;kstuk,a",
        "Hkkjr ljdkj",
        "vkidk Lokxr gS",
        "Hkkjr ljdkj ds fy, vkosnu",
    ] {
        assert!(looks_like_krutidev(kd), "{kd:?} should look like Kruti Dev");
    }
    for other in [
        "The quick brown fox jumps over the lazy dog",
        "Make a booking at the kiosk",
        "Kick back and relax",
        "Please send the spelling list today",
        "My rhythm by the gym",
        "IBPS PO and SBI Clerk",
        "भारत सरकार",
        "",
        "12345",
        "abc",
    ] {
        assert!(
            !looks_like_krutidev(other),
            "{other:?} should not look like Kruti Dev"
        );
    }
}

#[test]
fn large_input_is_linear() {
    // about 1.5 MB of Kruti Dev on one line; a quadratic implementation would take minutes
    let passages = include_str!("fixtures/passages_hi.txt").replace('\n', " ");
    let big_unicode = passages.repeat(80);
    let kd = to_krutidev(&big_unicode);
    let started = std::time::Instant::now();
    let back = to_unicode(&kd);
    assert_eq!(back, big_unicode);
    assert!(
        started.elapsed().as_secs() < 20,
        "to_unicode took {:?}",
        started.elapsed()
    );
}
