use serde::Deserialize;

use crate::model::{PruneRuleSet, Str};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct PruneRulesSchema {
    max_senses: usize,
    merge_pos: Vec<Box<str>>,
    suffixes: Vec<Box<str>>,
}

impl PruneRulesSchema {
    pub(crate) fn into_prune_rules(self) -> PruneRuleSet {
        PruneRuleSet {
            max_senses: self.max_senses,
            merge_pos: self.merge_pos.into_iter().map(Str::from).collect(),
            suffixes: self.suffixes.into_iter().map(Str::from).collect(),
        }
    }
}
