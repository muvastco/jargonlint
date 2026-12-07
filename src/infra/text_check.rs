use garde::Validate;

use crate::infra::length_check::LengthCheck;
use crate::model::TextRuleSet;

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
