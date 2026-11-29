use std::fs;
use anyhow::anyhow;
use regex::{self, RegexBuilder};
use walkdir::{IntoIter, WalkDir};

pub fn get_pattern(pattern: &str, insensitive: bool) -> Result<regex::Regex, regex::Error> {
    RegexBuilder::new(pattern)
        .case_insensitive(insensitive)
        .build()
}

pub struct FindFiles<I>
{
    filenames: I,
    recursive: bool,
    walk: Option<IntoIter>,
}

impl<I> FindFiles<I>
where
    I: Iterator,
    I::Item: AsRef<str>
{
    pub fn new(filenames: impl IntoIterator<IntoIter = I>, recursive: bool) -> Self {
        Self {filenames: filenames.into_iter(), recursive, walk: None}
    }
}

impl<I> Iterator for FindFiles<I>
where
    I: Iterator,
    I::Item: AsRef<str>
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
                let item = self.filenames.next()?;
                let next: &str = item.as_ref();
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