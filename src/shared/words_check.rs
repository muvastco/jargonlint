use garde::Validate;

use crate::model::WordConfig;

#[derive(Debug, Validate)]
pub(crate) struct WordsCheck {
    #[garde(range(min = 1))]
    skip_longer_than: usize,
}

impl WordsCheck {
    pub(crate) const fn new(words: &WordConfig) -> Self {
        Self {
            skip_longer_than: words.skip_longer_than,
        }
    }
}
