use anyhow::anyhow;
use std::fs::File;
use std::io::{BufRead, BufReader};

pub fn get_readers(
    name1: &str,
    name2: &str,
) -> anyhow::Result<(Box<dyn BufRead>, Box<dyn BufRead>)> {
    if name1 == "-" && name2 == "-" {
        return Err(anyhow!(r#"Both input files cannot be STDIN ("-")"#));
    }

    let open = |name: &str| -> anyhow::Result<Box<dyn BufRead>> {
        match name {
            "-" => Ok(Box::new(BufReader::new(std::io::stdin()))),
            _ => Ok(Box::new(BufReader::new(
                File::open(name).map_err(|e| anyhow!("{name}: {e}"))?,
            ))),
        }
    };

    Ok((open(name1)?, open(name2)?))
}
