use garde::Validate;

use crate::model::PathRuleSet;
use crate::shared::portable_check::PortableCheck;

#[derive(Debug, Validate)]
pub(crate) struct NameRulesCheck {
    #[garde(dive)]
    portable: PortableCheck,
}

impl NameRulesCheck {
    pub(crate) const fn new(rules: &PathRuleSet) -> Self {
        Self {
            portable: PortableCheck::new(&rules.portable),
        }
    }
}
