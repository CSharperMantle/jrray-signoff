use std::{
    borrow::Cow,
    fs::{read_to_string, File},
    io::{BufWriter, Write},
    path::PathBuf,
};

use clap::Parser;
use regex::Regex;

#[derive(Parser)]
struct Args {
    sign_off: String,
    filename: PathBuf,
}

const SIGNED_OFF_BY: &str = "Signed-off-by:";

fn main() {
    let args = Args::parse();
    let content = read_to_string(&args.filename).unwrap();
    let mut lines = content
        .lines()
        .filter_map(|line| (!line.starts_with("JJ:")).then_some(Cow::Borrowed(line)))
        .collect::<Vec<_>>();

    // Strip trailing empty lines
    while let Some(last) = lines.last() {
        if last.is_empty() {
            lines.pop();
        } else {
            break;
        }
    }

    if lines.is_empty() {
        eprintln!("Commit message is empty; skipping sign-off.");
        return;
    } else if !lines.iter().any(|line| line.starts_with(SIGNED_OFF_BY)) {
        if let Some(line) = lines.last() {
            // If the last line already looks like footer, don't insert a blank
            // line.
            let re = Regex::new(r"^[A-Z][A-Za-z-]*:").unwrap();
            if !re.is_match(line) {
                lines.push(Cow::Borrowed(""));
            }
        } else {
            // Empty?
            lines.push(Cow::Borrowed(""));
        }
        lines.push(Cow::Owned(format!("{SIGNED_OFF_BY} {}", args.sign_off)));
    } else {
        return;
    }

    let output_file = File::create(&args.filename).unwrap();
    let mut writer = BufWriter::new(output_file);
    for line in lines {
        writeln!(writer, "{line}").unwrap();
    }
    writer.flush().unwrap();
}
