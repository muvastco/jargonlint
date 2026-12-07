use core::num::NonZeroUsize;
use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock, Weak};

use regex::{Captures, Regex};

use crate::infra::pattern_schema::PatternSchema;
use crate::model::{Str, StrBuf, TextRuleSet};

static COMPILED: OnceLock<Mutex<HashMap<Str, Weak<Regex>>>> = OnceLock::new();

#[derive(Debug)]
pub struct Pattern(Arc<Regex>);

impl Pattern {
    pub fn captures_at(
        &self,
        text: &str,
        at: usize,
        (close, embed): (&str, &str),
        (closer, language): (&mut StrBuf, &mut StrBuf),
    ) -> Option<Vec<Option<(usize, usize)>>> {
        let found = self.0.captures_at(text, at)?;
        let groups = found
            .iter()
            .map(|group| group.map(|group| (group.start(), group.end())))
            .collect();
        for (template, out) in [(close, closer), (embed, language)] {
            let mut expanded = String::new();
            found.expand(template, &mut expanded);
            out.push_str(&expanded);
        }
        Some(groups)
    }

    pub fn find_at(&self, text: &str, at: usize) -> Option<(usize, usize)> {
        self.0
            .find_at(text, at)
            .map(|found| (found.start(), found.end()))
    }

    pub fn find_iter<'text>(&self, text: &'text str) -> impl Iterator<Item = (usize, &'text str)> {
        self.0
            .find_iter(text)
            .map(|found| (found.start(), found.as_str()))
    }

    pub fn first_groups<'text>(
        &'text self,
        text: &'text str,
    ) -> impl Iterator<Item = (usize, usize)> + 'text {
        self.0.captures_iter(text).filter_map(|found| {
            found
                .iter()
                .skip(NonZeroUsize::MIN.get())
                .flatten()
                .next()
                .map(|group| (group.start(), group.end()))
        })
    }

    pub fn is_match(&self, text: &str) -> bool {
        self.0.is_match(text)
    }

    pub(crate) fn new(text: &str) -> Result<Self, regex::Error> {
        let compiled = COMPILED.get_or_init(Mutex::default);
        if let Ok(known) = compiled.lock()
            && let Some(regex) = known.get(text).and_then(Weak::upgrade)
        {
            return Ok(Self(regex));
        }
        let regex = Arc::new(Regex::new(text)?);
        if let Ok(mut known) = compiled.lock() {
            known.extend([(Str::from(text), Arc::downgrade(&regex))]);
        }
        Ok(Self(regex))
    }

    pub fn strip(&self, text: &str, rules: &TextRuleSet) -> Str {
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

impl From<PatternSchema> for Pattern {
    fn from(schema: PatternSchema) -> Self {
        schema.0
    }
}
