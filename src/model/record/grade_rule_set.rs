use crate::shared::{Num, Traversal};

#[derive(Debug)]
pub struct GradeRuleSet {
    pub formulas_over_grade: usize,
    pub include: Traversal,
    pub max_file_bytes: usize,
    pub max_grade: Num,
    pub max_negative_words: usize,
    pub max_words: usize,
    pub skip_sentences_shorter_than: usize,
}
