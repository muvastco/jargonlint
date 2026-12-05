use std::collections::BTreeMap;

use jargonlint::{FilePath, Lint, Set, Span, SpanKind, Str};

use super::{Word, shared, span_words, where_is, word_kinds};

pub type Miss = (Str, Option<SpanKind>, Option<SpanKind>);

#[derive(Debug, Default)]
pub struct Score {
    hits: usize,
    misses: BTreeMap<Miss, (usize, Str)>,
    same_hits: usize,
    same_words: usize,
    words: usize,
}

impl Score {
    pub fn add(&mut self, lints: [&Lint; 2], path: &str, text: &str, proven: &Set<Miss>) {
        let [ours, oracle] = lints.map(|lint| word_kinds(lint, path, text));
        self.compare(path, ours, oracle, proven);
        let [mut mine, mut theirs] = lints.map(|lint| lint.check(FilePath::from(path), text).hits);
        mine.sort();
        theirs.sort();
        let same = shared(&mine, &theirs);
        self.same_hits += same;
        self.hits += mine.len() + theirs.len() - same;
    }

    pub fn add_kinds(&mut self, lint: &Lint, path: &str, text: &str, oracle: Vec<Word<'_>>) {
        let ours = word_kinds(lint, path, text);
        let checked = |kind: Option<SpanKind>| kind.filter(|kind| lint.syntax.check.contains(kind));
        for ((_line, _word, mine), (_at, _same, theirs)) in ours.iter().zip(&oracle) {
            match (checked(*mine), checked(*theirs)) {
                (Some(one), Some(two)) if one == two => {
                    self.same_hits += 1;
                    self.hits += 1;
                }
                (Some(_one), Some(_two)) => self.hits += 2,
                (Some(_one), None) | (None, Some(_one)) => self.hits += 1,
                (None, None) => {}
            }
        }
        self.compare(path, ours, oracle, &Set::new());
    }

    pub fn add_spans(&mut self, lint: &Lint, path: &str, text: &str, spans: &[Span]) {
        self.add_kinds(lint, path, text, span_words(lint, text, spans));
    }

    fn compare(
        &mut self,
        path: &str,
        ours: Vec<(usize, &str, Option<SpanKind>)>,
        oracle: Vec<Word<'_>>,
        proven: &Set<Miss>,
    ) {
        for ((line, word, mine), (_line, _word, theirs)) in ours.into_iter().zip(oracle) {
            self.words += 1;
            let key = (Str::lowercase(word), mine, theirs);
            if mine == theirs || proven.contains(&key) {
                self.same_words += 1;
                continue;
            }
            let entry = self
                .misses
                .entry(key)
                .or_insert_with(|| (0, where_is(path, line)));
            entry.0 += 1;
        }
    }

    pub const fn hit_hundredths(&self) -> Option<usize> {
        (self.same_hits * 10_000).checked_div(self.hits)
    }

    pub fn merge(&mut self, other: Self) {
        self.hits += other.hits;
        self.same_hits += other.same_hits;
        self.same_words += other.same_words;
        self.words += other.words;
        for (key, (count, at)) in other.misses {
            self.misses.entry(key).or_insert((0, at)).0 += count;
        }
    }

    pub const fn misses(&self) -> &BTreeMap<Miss, (usize, Str)> {
        &self.misses
    }

    pub const fn passes(&self) -> bool {
        self.same_words * 100 >= self.words * 99 && self.same_hits * 100 >= self.hits * 99
    }

    pub const fn word_hundredths(&self) -> Option<usize> {
        (self.same_words * 10_000).checked_div(self.words)
    }
}
