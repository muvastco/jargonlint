use serde::Deserialize;

use crate::models::{PruneRules, Str};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct PruneRulesSchema {
    suffixes: Vec<Box<str>>,
}

impl PruneRulesSchema {
    pub(crate) fn into_prune_rules(self) -> PruneRules {
        PruneRules {
            suffixes: self.suffixes.into_iter().map(Str::from).collect(),
        }
    }
}
