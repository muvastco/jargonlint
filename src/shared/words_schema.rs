use crate::model::TextRuleSet;
use crate::model::WordConfig;
use crate::shared::pattern_schema::PatternSchema;
use crate::shared::{Pattern, Str};
use serde::Deserialize;
use std::collections::HashMap;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct WordsSchema {
    common: Vec<Box<str>>,
    skip_longer_than: usize,
    skip_shorter_than: usize,
    terms: Vec<Box<str>>,
    ellipsis: char,
    escape: char,
    first_col: usize,
    first_line: usize,
    gap: PatternSchema,
    hide: Vec<PatternSchema>,
    indent: Box<str>,
    joiner: char,
    markup: Vec<PatternSchema>,
    newline: char,
    negative_words: PatternSchema,
    sentence_ends: Box<str>,
    escapes: HashMap<char, char>,
    word: PatternSchema,
}

impl WordsSchema {
    pub(crate) fn into_words(self) -> (WordConfig, TextRuleSet) {
        let rules = {
            TextRuleSet {
                ellipsis: self.ellipsis,
                escape: self.escape,
                first_col: self.first_col,
                first_line: self.first_line,
                gap: Pattern::from(self.gap),
                hide: self.hide.into_iter().map(Pattern::from).collect(),
                indent: Str::from(self.indent),
                joiner: self.joiner,
                markup: self.markup.into_iter().map(Pattern::from).collect(),
                newline: self.newline,
                negative_words: Pattern::from(self.negative_words),
                sentence_ends: Str::from(self.sentence_ends),
                escapes: self.escapes,
                word: Pattern::from(self.word),
            }
        };
        let config = {
            WordConfig {
                common: self.common.into_iter().map(Str::from).collect(),
                skip_longer_than: self.skip_longer_than,
                skip_shorter_than: self.skip_shorter_than,
                terms: self.terms.into_iter().map(Str::from).collect(),
            }
        };
        (config, rules)
    }
}
