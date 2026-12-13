use serde::Deserialize;

use crate::model::BranchConfig;
use crate::shared::Str;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct BranchSchema {
    cases: Vec<Box<str>>,
    current: Vec<Box<str>>,
    prefixes: Vec<Box<str>>,
    separator: Box<str>,
    skip: Vec<Box<str>>,
}

impl BranchSchema {
    pub(crate) fn into_branch(self) -> BranchConfig {
        BranchConfig {
            cases: self.cases.into_iter().map(Str::from).collect(),
            current: self.current.into_iter().map(Str::from).collect(),
            prefixes: self.prefixes.into_iter().map(Str::from).collect(),
            separator: Str::from(self.separator),
            skip: self.skip.into_iter().map(Str::from).collect(),
        }
    }
}
