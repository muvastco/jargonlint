use crate::models::{Pattern, Str};

#[derive(Debug)]
pub struct NameCase {
    pub first: Vec<Str>,
    pub max_words: Option<usize>,
    pub numbers: Vec<Str>,
    pub pattern: Option<Pattern>,
    pub rest: Vec<Str>,
    pub separator: Str,
}
