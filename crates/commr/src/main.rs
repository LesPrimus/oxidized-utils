use crate::cli::Args;
use clap::Parser;

mod cli;

fn main() {
    if let Err(e) = run(Args::parse()) {
        eprintln!("{e}");
        std::process::exit(1);
    }
}

fn run(args: Args) -> anyhow::Result<()> {
    dbg!(args);
    Ok(())
}
