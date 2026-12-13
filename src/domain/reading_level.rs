use crate::model::{Config, FormulaConfig, SyllableConfig};
use crate::shared::{Dictionary, Num};

#[derive(Debug)]
pub struct ReadingLevel {
    pub letters: Num,
    pub polysyllables: Num,
    pub syllables: Num,
    pub words: Num,
}

impl ReadingLevel {
    fn automated_readability(&self, formulas: &FormulaConfig) -> Num {
        &formulas.ari_letters * (&self.letters / &self.words) + &formulas.ari_words * &self.words
            - &formulas.ari_offset
    }

    fn coleman_liau(&self, formulas: &FormulaConfig) -> Num {
        &formulas.coleman_letters * (&formulas.percent * (&self.letters / &self.words))
            - &formulas.coleman_words * (&formulas.percent / &self.words)
            - &formulas.coleman_offset
    }

    fn flesch_kincaid(&self, formulas: &FormulaConfig) -> Num {
        &formulas.kincaid_words * &self.words
            + &formulas.kincaid_syllables * (&self.syllables / &self.words)
            - &formulas.kincaid_offset
    }

    pub fn grades(sentence: &str, dictionary: &Dictionary, config: &Config) -> Vec<Num> {
        let level = Self::measure(sentence, dictionary, config);
        let formulas = &config.formulas;
        [
            level.flesch_kincaid(formulas),
            level.gunning_fog(formulas),
            level.smog(formulas),
            level.coleman_liau(formulas),
            level.automated_readability(formulas),
        ]
        .iter()
        .map(|grade| grade.round(&config.grade.rounding_scale))
        .collect()
    }

    fn gunning_fog(&self, formulas: &FormulaConfig) -> Num {
        &formulas.fog_weight
            * (&formulas.percent * (&self.polysyllables / &self.words) + &self.words)
    }

    pub fn measure(sentence: &str, dictionary: &Dictionary, config: &Config) -> Self {
        let count = Num::from;
        let words: Vec<&str> = sentence
            .split_whitespace()
            .filter(|word| word.chars().any(char::is_alphabetic))
            .collect();
        let (total, polysyllables) = words
            .iter()
            .map(|word| Self::syllables(word, dictionary, &config.syllables))
            .fold((usize::MIN, usize::MIN), |(total, many), syllables| {
                (
                    total + syllables,
                    many + usize::from(syllables >= config.formulas.polysyllable),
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
            words: count(words.len().max(config.formulas.min_words)),
        }
    }

    fn smog(&self, formulas: &FormulaConfig) -> Num {
        &formulas.smog_weight * (&self.polysyllables * &formulas.smog_sample).sqrt()
            + &formulas.smog_offset
    }

    pub fn syllables(word: &str, dictionary: &Dictionary, syllables: &SyllableConfig) -> usize {
        let word = word.trim_matches(|ch: char| !ch.is_alphabetic());
        dictionary.lookup(word).map_or_else(
            || estimate(word, syllables),
            |count| count.max(syllables.min_per_word),
        )
    }
}

fn estimate(word: &str, syllables: &SyllableConfig) -> usize {
    let letters: Vec<char> = word
        .chars()
        .filter(char::is_ascii_alphabetic)
        .map(|ch| ch.to_ascii_lowercase())
        .collect();
    let vowel = |letter: &char| syllables.vowels.contains(letter);
    let mut count = letters
        .iter()
        .scan(false, |prev, letter| {
            let starts = vowel(letter) && !*prev;
            *prev = vowel(letter);
            Some(starts)
        })
        .filter(|starts| *starts)
        .count();
    count -=
        usize::from(letters.last() == Some(&syllables.silent) && count > syllables.min_per_word);
    if let [.., before, middle, last] = letters.as_slice() {
        count -= usize::from(
            *middle == syllables.silent
                && syllables.plural_ends.contains(last)
                && !vowel(before)
                && !syllables.keep_before.contains(before)
                && count > syllables.min_per_word,
        );
        count += usize::from(
            *middle == syllables.before_le && *last == syllables.silent && !vowel(before),
        );
    }
    count.max(syllables.min_per_word)
}
