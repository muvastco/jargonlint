use core::iter;
use core::num::NonZeroUsize;
use std::borrow::Cow;
use std::collections::BTreeMap;
use std::sync::Mutex;

use regex::Regex;

use crate::model::TextRuleSet;
use crate::shared::pattern_schema::PatternSchema;
use crate::shared::{Str, StrBuf};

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

    pub fn group_count(&self) -> usize {
        self.0
            .captures_len()
            .saturating_sub(NonZeroUsize::MIN.get())
    }

    pub fn groups<'text>(
        &'text self,
        text: &'text str,
    ) -> impl Iterator<Item = (usize, usize, usize)> + 'text {
        self.0.captures_iter(text).flat_map(|found| {
            (NonZeroUsize::MIN.get()..found.len()).filter_map(move |slot| {
                found
                    .get(slot)
                    .map(|group| (slot - NonZeroUsize::MIN.get(), group.start(), group.end()))
            })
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

    pub fn pairs<'text>(
        &'text self,
        text: &'text str,
    ) -> impl Iterator<Item = (&'text str, &'text str)> + 'text {
        self.0.captures_iter(text).filter_map(|found| {
            let mut groups = found.iter().skip(NonZeroUsize::MIN.get()).flatten();
            Some((groups.next()?.as_str(), groups.next()?.as_str()))
        })
    }

    fn strip(
        &self,
        text: &str,
        from: &[usize],
        rules: &TextRuleSet,
    ) -> Option<(String, Vec<usize>)> {
        if !self.0.is_match(text) {
            return None;
        }
        let newline = rules.newline;
        let mut out = (
            String::with_capacity(text.len()),
            Vec::with_capacity(from.len()),
        );
        let mut seen = usize::MIN;
        for found in self.0.captures_iter(text) {
            let Some(whole) = found.get(usize::MIN) else {
                continue;
            };
            keep(&mut out, text, from, (seen, whole.start()));
            let mut kept = usize::MIN;
            for group in found.iter().skip(NonZeroUsize::MIN.get()).flatten() {
                keep(&mut out, text, from, (group.start(), group.end()));
                kept += group.as_str().matches(newline).count();
            }
            if let Some(&at) = from.get(whole.start()) {
                for _line in kept..whole.as_str().matches(newline).count() {
                    out.0.push(newline);
                    out.1.extend(iter::repeat_n(at, newline.len_utf8()));
                }
            }
            seen = whole.end();
        }
        keep(&mut out, text, from, (seen, text.len()));
        Some(out)
    }

    pub fn strip_all<'text>(
        patterns: &[Self],
        text: &'text str,
        from: &'text [usize],
        rules: &TextRuleSet,
    ) -> (Cow<'text, str>, Cow<'text, [usize]>) {
        let mut kept = (Cow::Borrowed(text), Cow::Borrowed(from));
        for pattern in patterns {
            if let Some((cut, map)) = pattern.strip(&kept.0, &kept.1, rules) {
                kept = (Cow::Owned(cut), Cow::Owned(map));
            }
        }
        kept
    }

    pub fn text(&self) -> &str {
        self.0.as_str()
    }
}

impl From<PatternSchema> for Pattern {
    fn from(schema: PatternSchema) -> Self {
        schema.0
    }
}

fn keep(out: &mut (String, Vec<usize>), text: &str, from: &[usize], (start, end): (usize, usize)) {
    if let (Some(piece), Some(map)) = (text.get(start..end), from.get(start..end)) {
        out.0.push_str(piece);
        out.1.extend_from_slice(map);
    }
}
