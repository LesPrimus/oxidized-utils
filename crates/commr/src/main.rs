use crate::cli::Args;
use crate::utils::get_readers;
use anyhow::anyhow;
use clap::Parser;
use std::cmp::Ordering;
use std::io::BufRead;

mod cli;
mod utils;

struct NamedLines<'a, L> {
    lines: L,
    name: &'a str,
}

impl<'a, L> NamedLines<'a, L>
where
    L: Iterator<Item = std::io::Result<String>>,
{
    fn new(lines: L, name: &'a str) -> Self {
        Self { lines, name }
    }

    fn get_line(&mut self) -> anyhow::Result<Option<String>> {
        self.lines
            .next()
            .transpose()
            .map_err(|e| anyhow!("{}: {e}", self.name))
    }
}

fn main() {
    if let Err(e) = run(Args::parse()) {
        eprintln!("{e}");
        std::process::exit(1);
    }
}

fn run(args: Args) -> anyhow::Result<()> {
    let (reader1, reader2) = get_readers(&args.file1, &args.file2)?;
    find_common(
        NamedLines::new(reader1.lines(), &args.file1),
        NamedLines::new(reader2.lines(), &args.file2),
        &args,
    )
}

fn find_common<L1, L2>(
    mut x: NamedLines<L1>,
    mut y: NamedLines<L2>,
    args: &Args,
) -> anyhow::Result<()>
where
    L1: Iterator<Item = std::io::Result<String>>,
    L2: Iterator<Item = std::io::Result<String>>,
{
    let cmp = |a: &str, b: &str| {
        if args.insensitive {
            a.to_lowercase().cmp(&b.to_lowercase())
        } else {
            a.cmp(b)
        }
    };

    let print = |col: usize, line: &str| {
        let delim = args.delimiter.as_str();
        let prefix = match col {
            1 if !args.hide_col1 => String::new(),
            2 if !args.hide_col2 => {
                if args.hide_col1 {
                    String::new()
                } else {
                    delim.to_string()
                }
            }
            3 if !args.hide_col3 => {
                let visible = [args.hide_col1, args.hide_col2]
                    .iter()
                    .filter(|h| !**h)
                    .count();
                delim.repeat(visible)
            }
            _ => return,
        };
        println!("{prefix}{line}");
    };

    let (mut line1, mut line2) = (x.get_line()?, y.get_line()?);

    loop {
        match (&line1, &line2) {
            (None, None) => break,
            (Some(l), Some(u)) => match cmp(l, u) {
                Ordering::Equal => {
                    print(3, l);
                    line1 = x.get_line()?;
                    line2 = y.get_line()?;
                }
                Ordering::Less => {
                    print(1, l);
                    line1 = x.get_line()?;
                }
                Ordering::Greater => {
                    print(2, u);
                    line2 = y.get_line()?;
                }
            },
            (Some(l), None) => {
                print(1, l);
                line1 = x.get_line()?;
            }
            (None, Some(u)) => {
                print(2, u);
                line2 = y.get_line()?;
            }
        }
    }
    Ok(())
}
