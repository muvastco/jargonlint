use crate::model::{FormulaConfig, RuleSet, SyllableRuleSet};
use crate::shared::{Dictionary, Num};

#[derive(Debug)]
pub struct ReadingLevel {
    pub letters: Num,
    pub polysyllables: Num,
    pub syllables: Num,
    pub words: Num,
}

impl ReadingLevel {
    fn automated_readability(&self, rules: &FormulaConfig) -> Num {
        &rules.ari_letters * (&self.letters / &self.words) + &rules.ari_words * &self.words
            - &rules.ari_offset
    }

    fn coleman_liau(&self, rules: &FormulaConfig) -> Num {
        &rules.coleman_letters * (&rules.percent * (&self.letters / &self.words))
            - &rules.coleman_words * (&rules.percent / &self.words)
            - &rules.coleman_offset
    }

    fn flesch_kincaid(&self, rules: &FormulaConfig) -> Num {
        &rules.kincaid_words * &self.words
            + &rules.kincaid_syllables * (&self.syllables / &self.words)
            - &rules.kincaid_offset
    }

    pub fn grades(sentence: &str, dictionary: &Dictionary, rules: &RuleSet) -> Vec<Num> {
        let level = Self::measure(sentence, dictionary, rules);
        let formulas = &rules.formulas;
        [
            level.flesch_kincaid(formulas),
            level.gunning_fog(formulas),
            level.smog(formulas),
            level.coleman_liau(formulas),
            level.automated_readability(formulas),
        ]
        .iter()
        .map(|grade| grade.round(&rules.rounding_scale))
        .collect()
    }

    fn gunning_fog(&self, rules: &FormulaConfig) -> Num {
        &rules.fog_weight * (&rules.percent * (&self.polysyllables / &self.words) + &self.words)
    }

    pub fn measure(sentence: &str, dictionary: &Dictionary, rules: &RuleSet) -> Self {
        let count = Num::from;
        let words: Vec<&str> = sentence
            .split_whitespace()
            .filter(|word| word.chars().any(char::is_alphabetic))
            .collect();
        let (total, polysyllables) = words
            .iter()
            .map(|word| Self::syllables(word, dictionary, &rules.syllables))
            .fold((usize::MIN, usize::MIN), |(total, many), syllables| {
                (
                    total + syllables,
                    many + usize::from(syllables >= rules.formulas.polysyllable),
                )
            });
        Self {
            letters: count(
                words
                    .iter()
                    .map(|word| word.chars().filter(|ch| ch.is_alphabetic()).count())
                    .sum::<usize>(),
            ),
            polysyllables: count(polysyllables),
            syllables: count(total),
            words: count(words.len().max(rules.formulas.min_words)),
        }
    }

    fn smog(&self, rules: &FormulaConfig) -> Num {
        &rules.smog_weight * (&self.polysyllables * &rules.smog_sample).sqrt() + &rules.smog_offset
    }

    pub fn syllables(word: &str, dictionary: &Dictionary, rules: &SyllableRuleSet) -> usize {
        let word = word.trim_matches(|ch: char| !ch.is_alphabetic());
        dictionary.lookup(word).map_or_else(
            || estimate(word, rules),
            |count| count.max(rules.min_per_word),
        )
    }
}

fn estimate(word: &str, rules: &SyllableRuleSet) -> usize {
    let letters: Vec<char> = word
        .chars()
        .filter(char::is_ascii_alphabetic)
        .map(|ch| ch.to_ascii_lowercase())
        .collect();
    let vowel = |letter: &char| rules.vowels.contains(letter);
    let mut count = letters
        .iter()
        .scan(false, |prev, letter| {
            let starts = vowel(letter) && !*prev;
            *prev = vowel(letter);
            Some(starts)
        })
        .filter(|starts| *starts)
        .count();
    count -= usize::from(letters.last() == Some(&rules.silent) && count > rules.min_per_word);
    if let [.., before, middle, last] = letters.as_slice() {
        count -= usize::from(
            *middle == rules.silent
                && rules.plural_ends.contains(last)
                && !vowel(before)
                && !rules.keep_before.contains(before)
                && count > rules.min_per_word,
        );
        count += usize::from(*middle == rules.before_le && *last == rules.silent && !vowel(before));
    }
    count.max(rules.min_per_word)
}
