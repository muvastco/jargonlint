use garde::Validate;

use crate::model::SyllableConfig;
use crate::shared::length_check::LengthCheck;

#[derive(Debug, Validate)]
pub(crate) struct SyllablesCheck {
    #[garde(range(min = 1))]
    min_per_word: usize,
    #[garde(length(min = 1))]
    vowels: LengthCheck,
}

impl SyllablesCheck {
    pub(crate) const fn new(syllables: &SyllableConfig) -> Self {
        Self {
            min_per_word: syllables.min_per_word,
            vowels: LengthCheck::new(syllables.vowels.len()),
        }
    }
}
