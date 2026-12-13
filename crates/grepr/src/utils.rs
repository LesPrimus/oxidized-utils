use anyhow::anyhow;
use regex::{self, RegexBuilder};
use std::fs;
use std::fs::File;
use std::io::{BufRead, BufReader};
use walkdir::{self, WalkDir};

pub fn get_pattern(pattern: &str, insensitive: bool) -> Result<regex::Regex, regex::Error> {
    RegexBuilder::new(pattern)
        .case_insensitive(insensitive)
        .build()
}

pub struct FindFiles<I> {
    iter: I,
    recursive: bool,
    walk: Option<walkdir::IntoIter>,
}

impl<I> FindFiles<I>
where
    I: Iterator,
    I::Item: AsRef<str>,
{
    pub fn new<T>(files: T, recursive: bool) -> Self
    where
        T: IntoIterator<IntoIter = I>,
    {
        Self {
            iter: files.into_iter(),
            recursive,
            walk: None,
        }
    }
}

impl<I> Iterator for FindFiles<I>
where
    I: Iterator<Item: AsRef<str>>,
{
    type Item = anyhow::Result<String>;

    fn next(&mut self) -> Option<Self::Item> {
        loop {
            if let Some(walk) = self.walk.as_mut() {
                match walk.next() {
                    Some(Ok(entry)) if entry.path().is_file() => {
                        return Some(Ok(entry.path().display().to_string()));
                    }
                    Some(Ok(_)) => continue,
                    Some(Err(e)) => return Some(Err(e.into())),
                    None => {
                        self.walk = None;
                        continue;
                    }
                }
            }

            let item = self.iter.next()?;
            let filename = item.as_ref();
            if filename == "-" {
                return Some(Ok(filename.to_owned()));
            }
            match fs::metadata(filename) {
                Ok(meta) if !meta.is_dir() => return Some(Ok(filename.to_owned())),
                Ok(_) if self.recursive => {
                    self.walk = Some(WalkDir::new(filename).into_iter());
                }
                Ok(_) => return Some(Err(anyhow!("{filename} is a directory"))),
                Err(e) => return Some(Err(anyhow!("{filename}: {e}"))),
            }
        }
    }
}

pub fn open(filename: impl AsRef<str>) -> anyhow::Result<Box<dyn BufRead>> {
    let filename = filename.as_ref();
    match filename {
        "-" => Ok(Box::new(BufReader::new(std::io::stdin()))),
        _ => Ok(Box::new(BufReader::new(File::open(filename)?))),
    }
}
