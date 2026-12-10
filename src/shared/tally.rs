use core::fmt::{self, Display, Formatter};
use core::num::NonZeroUsize;
use std::collections::HashMap;

use crate::model::{PruneFilter, PruneRuleSet, Set, Str};

#[derive(Debug)]
pub struct Tally<'words>(pub HashMap<&'words str, usize>);

impl<'words> Tally<'words> {
    pub fn add(&mut self, word: &str) {
        if let Some(count) = self.0.get_mut(word) {
            *count += NonZeroUsize::MIN.get();
        }
    }

    fn has_base(&self, word: &str, suffixes: &[Str]) -> bool {
        suffixes.iter().any(|suffix| {
            word.strip_suffix(suffix.as_ref())
                .is_some_and(|base| self.0.contains_key(base))
        })
    }

    pub fn matching<Count>(
        &self,
        filter: &PruneFilter,
        outside: &Self,
        rules: &PruneRuleSet,
        syllables: Count,
    ) -> Set<&'words str>
    where
        Count: Fn(&str) -> usize,
    {
        let PruneFilter {
            has_base,
            max_count,
            longer_than,
            more_syllables_than,
            only_in,
            only_text,
            words,
        } = filter;
        let within = !only_in.is_empty() || *only_text;
        let max_count = max_count.or_else(|| {
            (!has_base
                && longer_than.is_none()
                && more_syllables_than.is_none()
                && !within
                && words.is_empty())
            .then_some(usize::MIN)
        });
        self.0
            .iter()
            .filter(|&(word, count)| {
                max_count.is_none_or(|max| *count <= max)
                    && longer_than.is_none_or(|length| word.chars().count() > length)
                    && more_syllables_than.is_none_or(|most| syllables(word) > most)
                    && (!within
                        || (*count > usize::MIN
                            && outside.0.get(word).is_none_or(|other| *other == usize::MIN)))
                    && (!has_base || self.has_base(word, &rules.suffixes))
                    && (words.is_empty()
                        || words.iter().any(|only| only.eq_ignore_ascii_case(word)))
            })
            .map(|(&word, _)| word)
            .collect()
    }

    pub fn new(words: &'words Set<Str>) -> Self {
        Self(
            words
                .0
                .iter()
                .map(|word| (word.as_ref(), usize::MIN))
                .collect::<HashMap<_, _>>(),
        )
    }
}

impl Display for Tally<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let mut sorted: Vec<(&&str, &usize)> = self.0.iter().collect();
        sorted.sort_by(|left, right| left.1.cmp(right.1).then_with(|| left.0.cmp(right.0)));
        for (word, count) in sorted {
            writeln!(f, "{count:>4} {word}")?;
        }
        Ok(())
    }
}
