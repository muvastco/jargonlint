use crate::shared::Str;

#[derive(Debug)]
pub struct PruneRuleSet {
    pub hint_words: usize,
    pub max_senses: usize,
    pub max_targets: usize,
    pub merge_pos: Vec<Str>,
    pub suffixes: Vec<Str>,
}
