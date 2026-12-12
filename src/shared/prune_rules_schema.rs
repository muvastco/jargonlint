use serde::Deserialize;

use crate::model::PruneRuleSet;
use crate::shared::Str;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct PruneRulesSchema {
    hint_words: usize,
    max_senses: usize,
    max_targets: usize,
    merge_pos: Vec<Box<str>>,
    suffixes: Vec<Box<str>>,
}

impl PruneRulesSchema {
    pub(crate) fn into_prune_rules(self) -> PruneRuleSet {
        PruneRuleSet {
            hint_words: self.hint_words,
            max_senses: self.max_senses,
            max_targets: self.max_targets,
            merge_pos: self.merge_pos.into_iter().map(Str::from).collect(),
            suffixes: self.suffixes.into_iter().map(Str::from).collect(),
        }
    }
}
