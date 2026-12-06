//! The command-line tool, end to end.

use std::io::Write;
use std::process::{Command, Stdio};

fn run(args: &[&str], stdin: &str) -> (i32, String, String) {
    let mut child = Command::new(env!("CARGO_BIN_EXE_krutidev"))
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("start krutidev");
    child
        .stdin
        .take()
        .unwrap()
        .write_all(stdin.as_bytes())
        .unwrap();
    let out = child.wait_with_output().unwrap();
    (
        out.status.code().unwrap_or(-1),
        String::from_utf8(out.stdout).unwrap(),
        String::from_utf8(out.stderr).unwrap(),
    )
}

#[test]
fn converts_piped_text_both_ways() {
    assert_eq!(
        run(&["to-unicode"], "Hkkjr ljdkj\n"),
        (0, "भारत सरकार\n".into(), String::new())
    );
    assert_eq!(
        run(&["to-krutidev", "-"], "भारत सरकार\n"),
        (0, "Hkkjr ljdkj\n".into(), String::new())
    );
    assert_eq!(run(&["u"], "fganh").1, "हिंदी");
}

#[test]
fn detect_sets_the_exit_code() {
    assert_eq!(
        run(&["detect"], "Hkkjr ljdkj dh ;kstuk,a"),
        (0, "krutidev\n".into(), String::new())
    );
    assert_eq!(
        run(&["detect"], "A plain English sentence."),
        (1, "other\n".into(), String::new())
    );
}

#[test]
fn reads_and_writes_files_and_drops_the_bom() {
    let dir = std::env::temp_dir().join(format!("krutidev-cli-test-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let input = dir.join("in.txt");
    let output = dir.join("out.txt");
    std::fs::write(&input, b"\xEF\xBB\xBFfo|kFkhZ").unwrap();
    let (code, stdout, stderr) = run(
        &[
            "to-unicode",
            input.to_str().unwrap(),
            "-o",
            output.to_str().unwrap(),
        ],
        "",
    );
    assert_eq!((code, stdout.as_str(), stderr.as_str()), (0, "", ""));
    assert_eq!(std::fs::read_to_string(&output).unwrap(), "विद्यार्थी");
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn bad_usage_is_reported() {
    let (code, _, stderr) = run(&["sideways"], "");
    assert_eq!(code, 2);
    assert!(stderr.contains("unknown command"));
    let (code, _, stderr) = run(&["to-unicode", "/no/such/file.txt"], "");
    assert_eq!(code, 2);
    assert!(stderr.contains("cannot read"));
    let (code, stdout, _) = run(&["--help"], "");
    assert_eq!(code, 0);
    assert!(stdout.contains("USAGE"));
}
