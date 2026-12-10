use garde::Validate;

use crate::model::PruneRuleSet;
use crate::shared::length_check::LengthCheck;

#[derive(Debug, Validate)]
pub(crate) struct PruneCheck {
    #[garde(length(min = 1))]
    suffixes: LengthCheck,
}

impl PruneCheck {
    pub(crate) const fn new(prune_rules: &PruneRuleSet) -> Self {
        Self {
            suffixes: LengthCheck::new(prune_rules.suffixes.len()),
        }
    }
}
