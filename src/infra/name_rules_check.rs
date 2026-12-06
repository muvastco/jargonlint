use garde::Validate;

use crate::infra::portable_check::PortableCheck;
use crate::models::NameRules;

#[derive(Debug, Validate)]
pub(crate) struct NameRulesCheck {
    #[garde(dive)]
    portable: PortableCheck,
}

impl NameRulesCheck {
    pub(crate) const fn new(rules: &NameRules) -> Self {
        Self {
            portable: PortableCheck::new(&rules.portable),
        }
    }
}
