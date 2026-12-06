//! `krutidev`: convert files or piped text between Kruti Dev and Unicode Hindi.

use std::fs;
use std::io::{self, Read, Write};
use std::process::ExitCode;

const HELP: &str = "\
krutidev: convert Hindi text between the Kruti Dev font encoding and Unicode

USAGE:
    krutidev <COMMAND> [FILE] [-o OUTPUT]

COMMANDS:
    to-unicode     Kruti Dev text  ->  Unicode Hindi        (short: u)
    to-krutidev    Unicode Hindi   ->  Kruti Dev text       (short: k)
    detect         Print 'krutidev' or 'other' for the text; exit code 0 or 1

ARGS:
    FILE           UTF-8 text file to read. Omit it, or use -, to read standard input.
    -o OUTPUT      Write the result to this file instead of standard output.

EXAMPLES:
    echo 'Hkkjr ljdkj' | krutidev to-unicode
    krutidev to-krutidev letter.txt -o letter-kd.txt
    krutidev detect old-export.txt && krutidev to-unicode old-export.txt -o fixed.txt

Kruti Dev output shows as Hindi only in a Kruti Dev font.
";

fn main() -> ExitCode {
    match run() {
        Ok(code) => code,
        Err(msg) => {
            eprintln!("krutidev: {msg}");
            ExitCode::from(2)
        }
    }
}

fn run() -> Result<ExitCode, String> {
    let mut command: Option<String> = None;
    let mut file: Option<String> = None;
    let mut output: Option<String> = None;

    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "-h" | "--help" | "help" => {
                print!("{HELP}");
                return Ok(ExitCode::SUCCESS);
            }
            "-V" | "--version" => {
                println!("krutidev {}", env!("CARGO_PKG_VERSION"));
                return Ok(ExitCode::SUCCESS);
            }
            "-o" | "--output" => {
                output = Some(args.next().ok_or("-o needs a file name")?);
            }
            _ if command.is_none() => command = Some(arg),
            _ if file.is_none() => file = Some(arg),
            _ => return Err(format!("unexpected argument '{arg}' (try --help)")),
        }
    }

    let Some(command) = command else {
        eprint!("{HELP}");
        return Ok(ExitCode::from(2));
    };

    let convert: Option<fn(&str) -> String> = match command.as_str() {
        "to-unicode" | "u" | "--to-unicode" => Some(krutidev::to_unicode),
        "to-krutidev" | "k" | "--to-krutidev" => Some(krutidev::to_krutidev),
        "detect" | "--detect" => None,
        other => return Err(format!("unknown command '{other}' (try --help)")),
    };

    let text = read_input(file.as_deref())?;

    let Some(convert) = convert else {
        let yes = krutidev::looks_like_krutidev(&text);
        println!("{}", if yes { "krutidev" } else { "other" });
        return Ok(if yes {
            ExitCode::SUCCESS
        } else {
            ExitCode::from(1)
        });
    };

    let result = convert(&text);
    match output {
        Some(path) => fs::write(&path, result).map_err(|e| format!("cannot write {path}: {e}"))?,
        None => {
            // a closed pipe (for example `| head`) is not an error worth reporting
            let _ = io::stdout().lock().write_all(result.as_bytes());
        }
    }
    Ok(ExitCode::SUCCESS)
}

fn read_input(file: Option<&str>) -> Result<String, String> {
    let bytes = match file {
        None | Some("-") => {
            let mut buf = Vec::new();
            io::stdin()
                .lock()
                .read_to_end(&mut buf)
                .map_err(|e| format!("cannot read standard input: {e}"))?;
            buf
        }
        Some(path) => fs::read(path).map_err(|e| format!("cannot read {path}: {e}"))?,
    };
    // drop a UTF-8 byte-order mark, which Windows editors add
    let bytes = bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(&bytes);
    String::from_utf8(bytes.to_vec())
        .map_err(|_| "the input is not UTF-8 text. Save the file as UTF-8 first (Kruti Dev text copied from Word is usually fine).".to_string())
}
