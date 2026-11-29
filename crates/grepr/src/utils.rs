use std::fs;
use anyhow::anyhow;
use regex::{self, RegexBuilder};
use walkdir::{IntoIter, WalkDir};

pub fn get_pattern(pattern: &str, insensitive: bool) -> Result<regex::Regex, regex::Error> {
    RegexBuilder::new(pattern)
        .case_insensitive(insensitive)
        .build()
}

pub struct FindFiles<'a, I>
where I: Iterator<Item = &'a str>
{
    filenames: I,
    recursive: bool,
    walk: Option<IntoIter>,
}

impl<'a, I> FindFiles<'a, I>
where I: Iterator<Item = &'a str>
{
    pub fn new(filenames: I, recursive: bool) -> Self {
        Self {filenames, recursive, walk: None}
    }
}

impl<'a, I> Iterator for FindFiles<'a, I>
where I: Iterator<Item = &'a str>
{
    type Item = anyhow::Result<String>;

    fn next(&mut self) -> Option<Self::Item> {
        loop {
            if let Some(walk) = self.walk.as_mut() {
                match walk.next() {
                    Some(Ok(entry)) if entry.path().is_file() => return Some(Ok(entry.path().display().to_string())) ,
                    Some(Ok(_)) => { continue },
                    Some(Err(e)) => return Some(Err(e.into())),
                    None => { self.walk = None; continue}
                }
            } else {
                let next = self.filenames.next()?;
                if next == "-" {
                    return Some(Ok(next.to_string()));
                }
                match fs::metadata(next) {
                    Ok(meta) if meta.is_dir() && !self.recursive => { return Some(Err(anyhow!("{next} is a directory")))},
                    Ok(meta) if meta.is_dir() => { self.walk = Some(WalkDir::new(next).into_iter()); continue}
                    Ok(_) => { return Some(Ok(next.to_string()))},
                    Err(e) => { return Some(Err(anyhow!("{next}: {e}")))}
                }
            }
        }
    }
}