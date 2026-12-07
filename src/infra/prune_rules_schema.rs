use serde::Deserialize;

use crate::model::{PruneRuleSet, Str};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct PruneRulesSchema {
    suffixes: Vec<Box<str>>,
}

impl PruneRulesSchema {
    pub(crate) fn into_prune_rules(self) -> PruneRuleSet {
        PruneRuleSet {
            suffixes: self.suffixes.into_iter().map(Str::from).collect(),
        }
    }
}
