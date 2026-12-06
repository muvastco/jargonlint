use garde::Validate;

use crate::model::FileConfig;

#[derive(Debug, Validate)]
pub(crate) struct FilesCheck {
    #[garde(range(min = 1))]
    skip_larger_than_bytes: u64,
    #[garde(range(min = 1))]
    skip_smaller_than_bytes: u64,
}

impl FilesCheck {
    pub(crate) const fn new(files: &FileConfig) -> Self {
        Self {
            skip_larger_than_bytes: files.skip_larger_than_bytes,
            skip_smaller_than_bytes: files.skip_smaller_than_bytes,
        }
    }
}
