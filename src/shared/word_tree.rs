use core::iter;
use core::str::SplitWhitespace;

use crate::model::{Sense, WordClass};
use crate::shared::{Dictionary, NonZeroUsize, Str};

#[derive(Debug)]
pub struct WordTree {
    entries: &'static str,
    entry_ends: &'static [u32],
    name: &'static str,
    none: &'static str,
    set_ends: &'static [u32],
    sets: &'static str,
    words: Dictionary,
}

impl WordTree {
    pub fn base(&self, word: &str) -> Option<&'static str> {
        let base = self.entry(word)?.split_whitespace().next()?;
        (base != self.none).then_some(base)
    }

    pub fn broader(&self, set: usize) -> impl Iterator<Item = usize> + use<> {
        let mut tokens = self.set_words_tokens(set);
        let count = tokens
            .as_mut()
            .map_or(usize::MIN, |&mut (_, count, _)| count);
        let mut tokens = tokens.map(|(_, _, tokens)| tokens);
        for _ in usize::MIN..count {
            let _word = tokens.as_mut().and_then(Iterator::next);
            let _number = tokens.as_mut().and_then(Iterator::next);
        }
        tokens
            .into_iter()
            .flatten()
            .filter_map(|id| id.parse().ok())
    }

    pub fn class(&self, word: &str) -> Option<WordClass> {
        let class = self
            .own(word)?
            .split_whitespace()
            .nth(NonZeroUsize::MIN.get())?;
        Some(if class == self.name {
            WordClass::Name
        } else {
            WordClass::Common
        })
    }

    fn entry(&self, word: &str) -> Option<&'static str> {
        line(self.entries, self.entry_ends, self.words.position(word)?)
    }

    pub fn known<'word>(&self, word: &'word str, suffixes: &[Str]) -> &'word str {
        if self.class(word).is_some() {
            return word;
        }
        for suffix in suffixes {
            if let Some(base) = word.strip_suffix(suffix.as_ref())
                && self.class(base).is_some()
            {
                return base;
            }
        }
        word
    }

    pub(crate) const fn new(
        words: Dictionary,
        entries: &'static str,
        entry_ends: &'static [u32],
        sets: &'static str,
        set_ends: &'static [u32],
        none: &'static str,
        name: &'static str,
    ) -> Self {
        Self {
            entries,
            entry_ends,
            name,
            none,
            set_ends,
            sets,
            words,
        }
    }

    fn own(&self, word: &str) -> Option<&'static str> {
        let entry = self.entry(word)?;
        let mut fields = entry.split_whitespace();
        let base = fields.next()?;
        if fields.next()? == self.none {
            self.entry(base)
        } else {
            Some(entry)
        }
    }

    pub fn pos(&self, set: usize) -> Option<&'static str> {
        line(self.sets, self.set_ends, set)?
            .split_whitespace()
            .next()
    }

    pub fn senses(&self, word: &str) -> impl Iterator<Item = Sense> + use<> {
        let mut tokens = self.own(word).map(str::split_whitespace);
        let _base = tokens.as_mut().and_then(Iterator::next);
        let _class = tokens.as_mut().and_then(Iterator::next);
        iter::from_fn(move || {
            let tokens = tokens.as_mut()?;
            Some(Sense {
                set: tokens.next()?.parse().ok()?,
                number: tokens.next()?.parse().ok()?,
            })
        })
    }

    fn set_words_tokens(
        &self,
        set: usize,
    ) -> Option<(&'static str, usize, SplitWhitespace<'static>)> {
        let mut tokens = line(self.sets, self.set_ends, set)?.split_whitespace();
        let pos = tokens.next()?;
        let count = tokens.next()?.parse().ok()?;
        Some((pos, count, tokens))
    }

    pub fn words(&self, set: usize) -> impl Iterator<Item = (&'static str, usize)> + use<> {
        let found = self.set_words_tokens(set);
        let count = found.as_ref().map_or(usize::MIN, |&(_, count, _)| count);
        let mut tokens = found.map(|(_, _, tokens)| tokens);
        iter::from_fn(move || {
            let tokens = tokens.as_mut()?;
            Some((tokens.next()?, tokens.next()?.parse().ok()?))
        })
        .take(count)
    }
}

fn line(text: &'static str, ends: &[u32], index: usize) -> Option<&'static str> {
    let start = match index.checked_sub(NonZeroUsize::MIN.get()) {
        Some(before) => usize::try_from(*ends.get(before)?).ok()?,
        None => usize::MIN,
    };
    text.get(start..usize::try_from(*ends.get(index)?).ok()?)
}
