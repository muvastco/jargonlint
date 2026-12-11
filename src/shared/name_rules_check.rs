use garde::Validate;

use crate::model::PathRuleSet;
use crate::shared::length_check::LengthCheck;
use crate::shared::portable_check::PortableCheck;

#[derive(Debug, Validate)]
pub(crate) struct NameRulesCheck {
    #[garde(dive)]
    portable: PortableCheck,
    #[garde(length(min = 1))]
    probe: LengthCheck,
}

impl NameRulesCheck {
    pub(crate) const fn new(rules: &PathRuleSet) -> Self {
        Self {
            portable: PortableCheck::new(&rules.portable),
            probe: LengthCheck::new(rules.probe.len()),
        }
    }
}
