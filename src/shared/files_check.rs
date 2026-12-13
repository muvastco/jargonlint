use garde::Validate;

use crate::model::FileConfig;
use crate::shared::length_check::LengthCheck;

#[derive(Debug, Validate)]
pub(crate) struct FilesCheck {
    #[garde(length(min = 1))]
    root: LengthCheck,
    #[garde(range(max = 1_000_000_000))]
    stdout_bytes: usize,
}

impl FilesCheck {
    pub(crate) fn new(files: &FileConfig) -> Self {
        Self {
            root: LengthCheck::new(files.root.len()),
            stdout_bytes: files.stdout_bytes,
        }
    }
}
