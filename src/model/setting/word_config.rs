use crate::shared::{Map, Pattern, Str};

#[derive(Debug)]
pub struct WordConfig {
    pub common: Vec<Str>,
    pub skip_longer_than: usize,
    pub skip_shorter_than: usize,
    pub terms: Vec<Str>,
    pub ellipsis: char,
    pub escape: char,
    pub first_col: usize,
    pub first_line: usize,
    pub gap: Pattern,
    pub hide: Vec<Pattern>,
    pub indent: Str,
    pub joiner: char,
    pub markup: Vec<Pattern>,
    pub newline: char,
    pub negative_words: Pattern,
    pub sentence_ends: Str,
    pub skip: Vec<Pattern>,
    pub escapes: Map<char, char>,
    pub word: Pattern,
}
