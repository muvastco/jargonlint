use garde::Validate;

use crate::model::PathConfig;
use crate::shared::length_check::LengthCheck;
use crate::shared::portable_check::PortableCheck;

#[derive(Debug, Validate)]
pub(crate) struct PathCheck {
    #[garde(dive)]
    limits: PortableCheck,
    #[garde(length(min = 1))]
    probe: LengthCheck,
}

impl PathCheck {
    pub(crate) const fn new(config: &PathConfig) -> Self {
        Self {
            limits: PortableCheck::new(&config.limits),
            probe: LengthCheck::new(config.probe.len()),
        }
    }
}
