use serde::Deserialize;

use crate::model::SyllableRuleSet;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct SyllableRulesSchema {
    before_le: char,
    keep_before: Vec<char>,
    min_per_word: usize,
    plural_ends: Vec<char>,
    silent: char,
    vowels: Vec<char>,
}

impl SyllableRulesSchema {
    pub(crate) fn into_syllable_rules(self) -> SyllableRuleSet {
        SyllableRuleSet {
            before_le: self.before_le,
            keep_before: self.keep_before,
            min_per_word: self.min_per_word,
            plural_ends: self.plural_ends,
            silent: self.silent,
            vowels: self.vowels,
        }
    }
}
