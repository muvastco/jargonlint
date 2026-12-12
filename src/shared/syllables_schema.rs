use serde::Deserialize;

use crate::model::SyllableConfig;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct SyllablesSchema {
    before_le: char,
    keep_before: Vec<char>,
    min_per_word: usize,
    plural_ends: Vec<char>,
    silent: char,
    vowels: Vec<char>,
}

impl SyllablesSchema {
    pub(crate) fn into_syllables(self) -> SyllableConfig {
        SyllableConfig {
            before_le: self.before_le,
            keep_before: self.keep_before,
            min_per_word: self.min_per_word,
            plural_ends: self.plural_ends,
            silent: self.silent,
            vowels: self.vowels,
        }
    }
}
