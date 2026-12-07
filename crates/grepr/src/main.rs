use anyhow::Context;
use crate::cli::Args;
use clap::Parser;
use crate::utils::FindFiles;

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

    for file in FindFiles::new(&args.files, args.recursive) {
        println!("{file:?}");
    }
    Ok(())
}
