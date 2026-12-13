use crate::cli::Args;
use crate::utils::{FindFiles, open};
use anyhow::Context;
use clap::Parser;
use regex::Regex;
use std::io::BufRead;

mod cli;
mod utils;

fn main() {
    if let Err(e) = run(Args::parse()) {
        eprintln!("{e:#}");
        std::process::exit(1);
    }
}

fn run(args: Args) -> anyhow::Result<()> {
    let pattern = utils::get_pattern(&args.pattern, args.insensitive)
        .with_context(|| format!(r#"Invalid pattern "{}""#, args.pattern))?;

    let multiple = args.files.len() > 1 || args.recursive;

    for file_name in FindFiles::new(&args.files, args.recursive) {
        let result = file_name.and_then(|f| grep_file(&f, &pattern, &args, multiple));
        if let Err(e) = result {
            eprintln!("{e:#}");
        }
    }
    Ok(())
}

fn grep_file(filename: &str, pattern: &Regex, args: &Args, multiple: bool) -> anyhow::Result<()> {
    let reader = open(filename).with_context(|| filename.to_string())?;
    let matches =
        find_lines(reader, pattern, args.invert).with_context(|| filename.to_string())?;

    let prefix = if multiple {
        format!("{filename}:")
    } else {
        String::new()
    };
    if args.count {
        println!("{prefix}{}", matches.len());
    } else {
        for entry in &matches {
            print!("{prefix}{entry}");
        }
    }
    Ok(())
}

fn find_lines(
    mut reader: impl BufRead,
    pattern: &Regex,
    invert: bool,
) -> anyhow::Result<Vec<String>> {
    let mut lines = Vec::new();
    let mut buf = String::new();

    loop {
        let bytes = reader.read_line(&mut buf)?;
        if bytes == 0 {
            break;
        }
        if pattern.is_match(&buf) != invert {
            lines.push(std::mem::take(&mut buf));
        }
        buf.clear()
    }
    Ok(lines)
}
