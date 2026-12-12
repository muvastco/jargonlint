use crate::domain::WordTreeLookup;
use crate::model::{Merge, PruneFilter, PruneRuleSet, WordTree};
use crate::shared::{BTreeMap, Display, Formatter, Map, NonZeroUsize, Set, Str, fmt, mem};

#[derive(Debug)]
pub struct Tally<'words>(pub Map<&'words str, usize>);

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
        (outside, texts): (&Self, &Self),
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
                            && outside.0.get(word).is_none_or(|other| *other == usize::MIN)
                            && (!*only_text
                                || texts.0.get(word).is_some_and(|used| *used > usize::MIN))))
                    && (!has_base || self.has_base(word, &rules.suffixes))
                    && (words.is_empty()
                        || words.iter().any(|only| only.eq_ignore_ascii_case(word)))
            })
            .map(|(&word, _)| word)
            .collect()
    }

    pub fn merges(&self, tree: &'static WordTree, rules: &PruneRuleSet) -> Vec<Merge<'words>> {
        let mut words: Vec<&'words str> = self.0.keys().copied().collect();
        words.sort_unstable();
        let mut links = Vec::with_capacity(words.len());
        for &word in &words {
            for suffix in &rules.suffixes {
                if let Some((&base, _)) = word
                    .strip_suffix(suffix.as_ref())
                    .and_then(|base| self.0.get_key_value(base))
                {
                    links.push((base, word, true));
                }
            }
        }
        let root = |word| {
            let Some(base) = WordTreeLookup(tree)
                .base(word)
                .filter(|base| self.0.contains_key(base))
            else {
                return word;
            };
            base
        };
        let senses: Map<&str, usize> = words
            .iter()
            .map(|&word| (word, WordTreeLookup(tree).senses(root(word)).count()))
            .collect();
        let mut by_set: BTreeMap<usize, Vec<&'words str>> = BTreeMap::new();
        for &word in &words {
            for sense in WordTreeLookup(tree).senses(root(word)) {
                let merged = WordTreeLookup(tree)
                    .pos(sense.set)
                    .is_some_and(|pos| rules.merge_pos.iter().any(|kind| kind.as_ref() == pos));
                if sense.number == NonZeroUsize::MIN.get() && merged {
                    by_set.entry(sense.set).or_default().push(word);
                }
            }
        }
        for set_words in by_set.values() {
            for (at, &left) in set_words.iter().enumerate() {
                for &right in set_words.iter().skip(at + NonZeroUsize::MIN.get()) {
                    let fewest = senses.get(left).min(senses.get(right));
                    if fewest.is_some_and(|count| *count <= rules.max_senses)
                        && !links.contains(&(left, right, true))
                    {
                        links.push((left, right, root(left) == root(right)));
                    }
                }
            }
        }
        let mut merges: Vec<Merge<'words>> = groups(links)
            .into_iter()
            .filter(|(group, _)| !group.is_empty())
            .map(|(group, form)| {
                let mut uses: Vec<(&str, usize)> = group
                    .into_iter()
                    .filter_map(|word| Some((word, *self.0.get(word)?)))
                    .collect();
                uses.sort_by(|left, right| right.1.cmp(&left.1).then_with(|| left.0.cmp(right.0)));
                let rewrites = uses
                    .iter()
                    .skip(NonZeroUsize::MIN.get())
                    .map(|&(_, count)| count)
                    .sum();
                Merge {
                    rewrites,
                    form,
                    uses,
                }
            })
            .collect();
        merges.sort_by(|left, right| {
            left.rewrites
                .cmp(&right.rewrites)
                .then_with(|| left.uses.cmp(&right.uses))
        });
        merges
    }

    pub fn new(words: &'words Set<Str>) -> Self {
        Self(
            words
                .0
                .iter()
                .map(|word| (word.as_ref(), usize::MIN))
                .collect::<Map<_, _>>(),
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

fn groups<'words>(links: Vec<(&'words str, &'words str, bool)>) -> Vec<(Vec<&'words str>, bool)> {
    let mut groups: Vec<(Vec<&'words str>, bool)> = Vec::with_capacity(links.len());
    let mut group_of: Map<&str, usize> = Map::with_capacity(links.len());
    for (left, right, form) in links {
        let index = match (group_of.get(left).copied(), group_of.get(right).copied()) {
            (Some(kept), Some(other)) if kept != other => {
                let Some((words, other_form)) = groups.get_mut(other).map(mem::take) else {
                    continue;
                };
                for &word in &words {
                    let _old = group_of.insert(word, kept);
                }
                if let Some(group) = groups.get_mut(kept) {
                    group.0.extend(words);
                    group.1 &= other_form;
                }
                kept
            }
            (Some(index), _) | (_, Some(index)) => index,
            (None, None) => {
                groups.push((Vec::with_capacity(usize::MIN), true));
                groups.len() - NonZeroUsize::MIN.get()
            }
        };
        if let Some(group) = groups.get_mut(index) {
            for word in [left, right] {
                if group_of.insert(word, index).is_none() {
                    group.0.push(word);
                }
            }
            group.1 &= form;
        }
    }
    groups
}
