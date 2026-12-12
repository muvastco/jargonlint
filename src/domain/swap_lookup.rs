use crate::domain::{Tally, WordTreeLookup};
use crate::model::{
    Merge, PruneRuleSet, Sense, Swap, SwapKeep, SwapLink, SwapList, SwapTarget, WordClass, WordTree,
};
use crate::shared::Set;

#[derive(Debug)]
pub struct SwapLookup<'lookup, 'words> {
    pub rules: &'lookup PruneRuleSet,
    pub tally: &'lookup Tally<'words>,
    pub texts: &'lookup Tally<'words>,
    pub tree: &'static WordTree,
    pub upper: &'lookup Tally<'words>,
}

impl<'words> SwapLookup<'_, 'words> {
    fn count(tally: &Tally<'_>, word: &str) -> usize {
        match tally.0.get(word) {
            Some(&count) => count,
            None => usize::MIN,
        }
    }

    fn keep(&self, word: &str, class: Option<WordClass>) -> Option<SwapKeep> {
        let texts = Self::count(self.texts, word);
        if class == Some(WordClass::Name) {
            Some(SwapKeep::Name)
        } else if texts == usize::MIN && Self::count(self.tally, word) > usize::MIN {
            Some(SwapKeep::NamesOnly)
        } else if class.is_none() && texts > usize::MIN && Self::count(self.upper, word) == texts {
            Some(SwapKeep::UpperCase)
        } else {
            None
        }
    }

    pub fn list(&self, rare: &[&'words str], merges: Vec<Merge<'words>>) -> SwapList<'words> {
        let mut kept = Set::new();
        let mut cut = Set::new();
        for merge in &merges {
            let mut words = merge.uses.iter().map(|&(word, _)| word);
            kept.0.extend(words.next());
            cut.0.extend(words);
        }
        let mut skip: Set<&str> = rare.iter().copied().collect();
        skip.0.extend(cut.0.iter().copied());
        let swaps: Vec<Swap<'words>> = rare
            .iter()
            .filter(|&&word| !cut.contains(word))
            .map(|&word| {
                let class = WordTreeLookup(self.tree)
                    .class(WordTreeLookup(self.tree).known(word, &self.rules.suffixes));
                let keep = self.keep(word, class);
                let targets = if keep.is_some() {
                    Vec::with_capacity(usize::MIN)
                } else {
                    self.targets(word, &skip)
                };
                Swap {
                    class,
                    keep,
                    targets,
                    uses: Self::count(self.tally, word),
                    word,
                }
            })
            .collect();
        cut.0.extend(
            swaps
                .iter()
                .filter(|swap| !swap.targets.is_empty() && !kept.contains(swap.word))
                .map(|swap| swap.word),
        );
        SwapList {
            best_case: self.tally.0.len().saturating_sub(cut.0.len()),
            merges,
            swaps,
            words: self.tally.0.len(),
        }
    }

    fn targets(&self, word: &str, skip: &Set<&str>) -> Vec<SwapTarget<'words>> {
        let mut senses: Vec<Sense> = WordTreeLookup(self.tree)
            .senses(WordTreeLookup(self.tree).known(word, &self.rules.suffixes))
            .collect();
        senses.sort_by_key(|sense| (sense.number, sense.set));
        let mut targets: Vec<SwapTarget<'words>> = Vec::with_capacity(self.rules.max_targets);
        for sense in &senses {
            let mut links = vec![(SwapLink::Same, sense.set)];
            links.extend(
                WordTreeLookup(self.tree)
                    .broader(sense.set)
                    .map(|set| (SwapLink::Broader, set)),
            );
            for (link, set) in links {
                for (target, _) in WordTreeLookup(self.tree).words(set) {
                    let Some((&key, &uses)) = self.tally.0.get_key_value(target) else {
                        continue;
                    };
                    if key == word
                        || uses == usize::MIN
                        || skip.contains(key)
                        || targets.iter().any(|found| found.word == key)
                    {
                        continue;
                    }
                    if targets.len() == self.rules.max_targets {
                        return targets;
                    }
                    targets.push(SwapTarget {
                        hint: WordTreeLookup(self.tree)
                            .words(set)
                            .map(|(other, _)| other)
                            .filter(|&other| other != key && other != word && !skip.contains(other))
                            .take(self.rules.hint_words)
                            .collect(),
                        link,
                        sense: sense.number,
                        senses: senses.len(),
                        uses,
                        word: key,
                    });
                }
            }
        }
        targets
    }
}
