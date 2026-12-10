use garde::Validate;

use crate::model::SyllableRuleSet;
use crate::shared::length_check::LengthCheck;

#[derive(Debug, Validate)]
pub(crate) struct SyllablesCheck {
    #[garde(range(min = 1))]
    min_per_word: usize,
    #[garde(length(min = 1))]
    vowels: LengthCheck,
}

impl SyllablesCheck {
    pub(crate) const fn new(syllable_rules: &SyllableRuleSet) -> Self {
        Self {
            min_per_word: syllable_rules.min_per_word,
            vowels: LengthCheck::new(syllable_rules.vowels.len()),
        }
    }
}
