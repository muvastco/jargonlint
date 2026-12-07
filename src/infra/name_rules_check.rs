use garde::Validate;

use crate::infra::portable_check::PortableCheck;
use crate::model::NameRuleSet;

#[derive(Debug, Validate)]
pub(crate) struct NameRulesCheck {
    #[garde(dive)]
    portable: PortableCheck,
}

impl NameRulesCheck {
    pub(crate) const fn new(rules: &NameRuleSet) -> Self {
        Self {
            portable: PortableCheck::new(&rules.portable),
        }
    }
}
