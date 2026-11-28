use regex::{self, RegexBuilder};

pub fn get_pattern(pattern: &str, insensitive: bool) -> Result<regex::Regex, regex::Error> {
    RegexBuilder::new(pattern)
        .case_insensitive(insensitive)
        .build()
}