use serde::Deserialize;

use crate::model::SkipConfig;
use crate::shared::Str;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct SkipSchema {
    gitignored: bool,
    larger_than_bytes: u64,
    paths: Vec<Box<str>>,
    smaller_than_bytes: u64,
}

impl SkipSchema {
    pub(crate) fn into_skip(self) -> SkipConfig {
        SkipConfig {
            gitignored: self.gitignored,
            larger_than_bytes: self.larger_than_bytes,
            paths: self.paths.into_iter().map(Str::from).collect(),
            smaller_than_bytes: self.smaller_than_bytes,
        }
    }
}
