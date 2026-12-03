use crate::models::{Str, TextPattern};

#[derive(Debug)]
pub struct TextRules {
    pub ellipsis: char,
    pub escape: char,
    pub first_col: usize,
    pub first_line: usize,
    pub heading: TextPattern,
    pub hide: Vec<TextPattern>,
    pub indent: Str,
    pub joiner: char,
    pub markup: Vec<TextPattern>,
    pub newline: char,
    pub negative_words: TextPattern,
    pub sentence_ends: Str,
    pub starts: TextPattern,
    pub word: TextPattern,
}
