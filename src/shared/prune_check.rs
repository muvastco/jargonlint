use garde::Validate;

use crate::model::PruneRuleSet;
use crate::shared::length_check::LengthCheck;

#[derive(Debug, Validate)]
pub(crate) struct PruneCheck {
    #[garde(range(min = 1))]
    max_senses: usize,
    #[garde(range(min = 1))]
    max_targets: usize,
    #[garde(length(min = 1))]
    merge_pos: LengthCheck,
    #[garde(length(min = 1))]
    suffixes: LengthCheck,
}

impl PruneCheck {
    pub(crate) const fn new(prune_rules: &PruneRuleSet) -> Self {
        Self {
            max_senses: prune_rules.max_senses,
            max_targets: prune_rules.max_targets,
            merge_pos: LengthCheck::new(prune_rules.merge_pos.len()),
            suffixes: LengthCheck::new(prune_rules.suffixes.len()),
        }
    }
}
