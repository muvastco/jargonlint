use garde::Validate;

use crate::model::PortableRuleSet;

#[derive(Debug, Validate)]
pub(crate) struct PortableCheck {
    #[garde(range(min = 1))]
    max_name_bytes: usize,
    #[garde(range(min = 1))]
    max_path_bytes: usize,
}

impl PortableCheck {
    pub(crate) const fn new(portable: &PortableRuleSet) -> Self {
        Self {
            max_name_bytes: portable.max_name_bytes,
            max_path_bytes: portable.max_path_bytes,
        }
    }
}
