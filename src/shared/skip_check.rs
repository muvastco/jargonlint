use garde::Validate;

use crate::model::SkipConfig;

#[derive(Debug, Validate)]
pub(crate) struct SkipCheck {
    #[garde(range(min = 1))]
    larger_than_bytes: u64,
    #[garde(range(min = 1))]
    smaller_than_bytes: u64,
}

impl SkipCheck {
    pub(crate) const fn new(skip: &SkipConfig) -> Self {
        Self {
            larger_than_bytes: skip.larger_than_bytes,
            smaller_than_bytes: skip.smaller_than_bytes,
        }
    }
}
