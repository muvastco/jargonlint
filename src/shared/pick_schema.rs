use serde::Deserialize;

use crate::model::PickConfig;
use crate::shared::Str;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct PickSchema {
    check: Vec<Box<str>>,
    skip: Vec<Box<str>>,
}

impl PickSchema {
    pub(crate) fn into_pick(self) -> PickConfig {
        PickConfig {
            check: self.check.into_iter().map(Str::from).collect(),
            skip: self.skip.into_iter().map(Str::from).collect(),
        }
    }
}
