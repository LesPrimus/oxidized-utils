use clap::Parser;

#[derive(Debug, Parser)]
pub struct Args {
    pub file1: String,
    pub file2: String,

    #[arg(short = '1')]
    pub hide_col1: bool,

    #[arg(short = '2')]
    pub hide_col2: bool,

    #[arg(short = '3')]
    pub hide_col3: bool,

    #[arg(default_value = "\t", short = 'd', long = "output-delimiter")]
    pub delimiter: String,

    #[arg(short, long)]
    pub insensitive: bool,
}
