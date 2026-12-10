use core::num::NonZeroUsize;
use std::borrow::Cow;
use std::collections::BTreeMap;
use std::sync::Mutex;

use regex::{Captures, Regex};

use crate::model::{Str, StrBuf, TextRuleSet};
use crate::shared::pattern_schema::PatternSchema;

static COMPILED: Mutex<BTreeMap<Str, &'static Mutex<Option<&'static Regex>>>> =
    Mutex::new(BTreeMap::new());

#[derive(Debug)]
pub struct Pattern(&'static Regex);

impl Pattern {
    pub fn captures_at(
        &self,
        text: &str,
        at: usize,
        (close, embed): (&str, &str),
        (closer, language, groups): (&mut StrBuf, &mut StrBuf, &mut Vec<Option<(usize, usize)>>),
    ) -> bool {
        groups.clear();
        let Some(found) = self.0.captures_at(text, at) else {
            return false;
        };
        groups.extend(
            found
                .iter()
                .map(|group| group.map(|group| (group.start(), group.end()))),
        );
        for (template, out) in [(close, closer), (embed, language)] {
            found.expand(template, &mut out.0);
        }
        true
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
        let slot: &'static Mutex<Option<&'static Regex>> = match COMPILED.lock() {
            Ok(mut known) => known
                .entry(Str::from(text))
                .or_insert_with(|| Box::leak(Box::default())),
            Err(_broken) => return Ok(Self(Box::leak(Box::new(Regex::new(text)?)))),
        };
        let Ok(mut compiled) = slot.lock() else {
            return Ok(Self(Box::leak(Box::new(Regex::new(text)?))));
        };
        if let Some(regex) = *compiled {
            return Ok(Self(regex));
        }
        let regex: &'static Regex = Box::leak(Box::new(Regex::new(text)?));
        *compiled = Some(regex);
        Ok(Self(regex))
    }

    fn strip<'text>(&self, text: &'text str, rules: &TextRuleSet) -> Cow<'text, str> {
        let newline = rules.newline;
        self.0
            .replace_all(text, |found: &Captures<'_>| -> Cow<'text, str> {
                let lines = found
                    .get(usize::MIN)
                    .map_or(usize::MIN, |whole| whole.as_str().matches(newline).count());
                let mut groups = found
                    .iter()
                    .skip(NonZeroUsize::MIN.get())
                    .flatten()
                    .filter_map(|group| text.get(group.range()));
                let (first, second) = (groups.next(), groups.next());
                if let (Some(only), None) = (first, second)
                    && only.matches(newline).count() == lines
                {
                    return Cow::Borrowed(only);
                }
                let mut out: String = first.into_iter().chain(second).chain(groups).collect();
                (out.matches(newline).count()..lines).for_each(|_| out.push(newline));
                Cow::Owned(out)
            })
    }

    pub fn strip_all(patterns: &[Self], text: &str, rules: &TextRuleSet) -> Str {
        let mut kept = Cow::Borrowed(text);
        for pattern in patterns {
            if pattern.is_match(&kept)
                && let Cow::Owned(cut) = pattern.strip(&kept, rules)
            {
                kept = Cow::Owned(cut);
            }
        }
        Str(kept.into_owned())
    }
}

impl From<PatternSchema> for Pattern {
    fn from(schema: PatternSchema) -> Self {
        schema.0
    }
}
