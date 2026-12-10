use crate::model::Str;

#[derive(Debug)]
pub struct PruneRuleSet {
    pub max_senses: usize,
    pub merge_pos: Vec<Str>,
    pub suffixes: Vec<Str>,
}
