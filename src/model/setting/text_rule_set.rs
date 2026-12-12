use crate::shared::{Map, Pattern, Str};

#[derive(Debug)]
pub struct TextRuleSet {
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
    pub escapes: Map<char, char>,
    pub word: Pattern,
}
