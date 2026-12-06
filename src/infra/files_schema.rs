use serde::Deserialize;

use crate::model::{FileConfig, Str};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct FilesSchema {
    exclude: Vec<Box<str>>,
    include: Vec<Box<str>>,
    skip_gitignored: bool,
    skip_larger_than_bytes: u64,
    skip_smaller_than_bytes: u64,
}

impl FilesSchema {
    pub(crate) fn into_files(self) -> FileConfig {
        FileConfig {
            exclude: self.exclude.into_iter().map(Str::from).collect(),
            include: self.include.into_iter().map(Str::from).collect(),
            skip_gitignored: self.skip_gitignored,
            skip_larger_than_bytes: self.skip_larger_than_bytes,
            skip_smaller_than_bytes: self.skip_smaller_than_bytes,
        }
    }
}
