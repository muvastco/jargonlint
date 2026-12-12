use crate::model::{FieldRule, SectionRule};
use crate::shared::{Pattern, Str};

#[derive(Debug)]
pub struct TermRuleSet {
    pub consistent_letters: Str,
    pub consistent_pos: Str,
    pub fields: Vec<FieldRule>,
    pub max_consistent: usize,
    pub max_heading_words: usize,
    pub max_line_gap: usize,
    pub min_code: usize,
    pub min_siblings: usize,
    pub min_word: usize,
    pub nested: Pattern,
    pub pascal: Pattern,
    pub roles: Vec<Str>,
    pub sections: Vec<SectionRule>,
    pub share: usize,
    pub stop: Vec<Str>,
    pub suffixes: Vec<(Str, Str)>,
    pub title_skip: Pattern,
}
