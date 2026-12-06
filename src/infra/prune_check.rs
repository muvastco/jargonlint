use garde::Validate;

use crate::infra::length_check::LengthCheck;
use crate::models::PruneRules;

#[derive(Debug, Validate)]
pub(crate) struct PruneCheck {
    #[garde(length(min = 1))]
    suffixes: LengthCheck,
}

impl PruneCheck {
    pub(crate) const fn new(prune_rules: &PruneRules) -> Self {
        Self {
            suffixes: LengthCheck::new(prune_rules.suffixes.len()),
        }
    }
}
