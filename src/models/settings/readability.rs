use crate::models::{Num, Str};

#[derive(Debug)]
pub struct Readability {
    pub formulas_over_grade: usize,
    pub include: Vec<Str>,
    pub max_file_bytes: usize,
    pub max_grade: Num,
    pub max_negative_words: usize,
    pub max_words: usize,
    pub skip_sentences_shorter_than: usize,
}
