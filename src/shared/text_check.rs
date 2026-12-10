use garde::Validate;

use crate::model::TextRuleSet;
use crate::shared::length_check::LengthCheck;

#[derive(Debug, Validate)]
pub(crate) struct TextCheck {
    #[garde(length(min = 1))]
    sentence_ends: LengthCheck,
}

impl TextCheck {
    pub(crate) fn new(text_rules: &TextRuleSet) -> Self {
        Self {
            sentence_ends: LengthCheck::new(text_rules.sentence_ends.len()),
        }
    }
}
