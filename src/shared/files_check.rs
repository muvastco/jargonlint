use garde::Validate;

use crate::model::FileRuleSet;
use crate::shared::length_check::LengthCheck;

#[derive(Debug, Validate)]
pub(crate) struct FilesCheck {
    #[garde(length(min = 1))]
    root: LengthCheck,
    #[garde(range(max = 1_000_000_000))]
    stdout_bytes: usize,
}

impl FilesCheck {
    pub(crate) fn new(rules: &FileRuleSet) -> Self {
        Self {
            root: LengthCheck::new(rules.root.len()),
            stdout_bytes: rules.stdout_bytes,
        }
    }
}
