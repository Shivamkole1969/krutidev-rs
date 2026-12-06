//! Differential test against the JavaScript reference implementation.
//!
//! The fixtures are written by `tools/gen_fuzz.js` (random Kruti Dev strings, random Devanagari,
//! shuffled real sentences). They are kept in the git repository but left out of the published
//! crate, so this test reports "skipped" there.

use std::fs;
use std::path::Path;

fn cases(name: &str) -> Option<Vec<(String, String)>> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
    let input = fs::read_to_string(dir.join(format!("{name}.in"))).ok()?;
    let output = fs::read_to_string(dir.join(format!("{name}.out"))).ok()?;
    let a: Vec<&str> = input
        .strip_suffix('\n')
        .unwrap_or(&input)
        .split('\n')
        .collect();
    let b: Vec<&str> = output
        .strip_suffix('\n')
        .unwrap_or(&output)
        .split('\n')
        .collect();
    assert_eq!(a.len(), b.len(), "{name}: fixture files are out of step");
    Some(
        a.into_iter()
            .zip(b)
            .map(|(x, y)| (x.to_string(), y.to_string()))
            .collect(),
    )
}

fn run(name: &str, f: impl Fn(&str) -> String) {
    let Some(cases) = cases(name) else {
        eprintln!("{name}: fixtures not present, skipped");
        return;
    };
    let mut bad = 0;
    for (i, (input, want)) in cases.iter().enumerate() {
        let got = f(input);
        if &got != want {
            bad += 1;
            if bad <= 10 {
                eprintln!(
                    "{name} line {}:\n  in:   {:?}\n  got:  {:?}\n  want: {:?}",
                    i + 1,
                    input,
                    got,
                    want
                );
            }
        }
    }
    assert_eq!(
        bad,
        0,
        "{name}: {bad} of {} cases differ from the reference",
        cases.len()
    );
}

#[test]
fn kruti_dev_to_unicode_matches_reference() {
    run("fuzz_k2u", krutidev::to_unicode);
}

#[test]
fn unicode_to_kruti_dev_matches_reference() {
    run("fuzz_u2k", krutidev::to_krutidev);
}

#[test]
fn detector_matches_reference() {
    run("fuzz_detect", |s| {
        if krutidev::looks_like_krutidev(s) {
            "1".into()
        } else {
            "0".into()
        }
    });
}
