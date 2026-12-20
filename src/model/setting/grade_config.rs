use crate::shared::{Num, Str};

#[derive(Debug)]
pub struct GradeConfig {
    pub check: Vec<Str>,
    pub formulas_over: usize,
    pub max: Num,
    pub max_file_bytes: usize,
    pub max_negative_words: usize,
    pub max_words: usize,
    pub rounding_scale: Num,
    pub size_check: Vec<Str>,
    pub skip_sentences_shorter_than: usize,
}
