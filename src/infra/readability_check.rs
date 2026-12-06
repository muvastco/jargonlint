use garde::Validate;

use crate::models::Readability;

#[derive(Debug, Validate)]
pub(crate) struct ReadabilityCheck {
    #[garde(range(min = 1, max = 5))]
    formulas_over_grade: usize,
    #[garde(range(min = 1))]
    max_file_bytes: usize,
    #[garde(range(min = 1))]
    max_words: usize,
}

impl ReadabilityCheck {
    pub(crate) const fn new(readability: &Readability) -> Self {
        Self {
            formulas_over_grade: readability.formulas_over_grade,
            max_file_bytes: readability.max_file_bytes,
            max_words: readability.max_words,
        }
    }
}
