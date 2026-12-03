use core::num::NonZeroUsize;

use regex::{Captures, Regex};

use crate::models::{Str, TextRules};

#[derive(Debug)]
pub struct Pattern(Regex);

impl Pattern {
    pub fn find_iter<'text>(&self, text: &'text str) -> impl Iterator<Item = (usize, &'text str)> {
        self.0
            .find_iter(text)
            .map(|found| (found.start(), found.as_str()))
    }

    pub fn is_match(&self, text: &str) -> bool {
        self.0.is_match(text)
    }

    pub(crate) fn new(text: &str) -> Result<Self, regex::Error> {
        Regex::new(text).map(Self)
    }

    pub fn strip(&self, text: &str, rules: &TextRules) -> Str {
        let kept = self.0.replace_all(text, |found: &Captures<'_>| -> String {
            let mut out: String = found
                .iter()
                .skip(NonZeroUsize::MIN.get())
                .flatten()
                .map(|group| group.as_str())
                .collect();
            let lines = found.get(usize::MIN).map_or(usize::MIN, |whole| {
                whole.as_str().matches(rules.newline).count()
            });
            let kept_lines = out.matches(rules.newline).count();
            (kept_lines..lines).for_each(|_| out.push(rules.newline));
            out
        });
        Str::from(kept.as_ref())
    }
}
