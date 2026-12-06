use serde::Deserialize;

use crate::infra::pattern_schema::PatternSchema;
use crate::model::{Str, TextRuleSet};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct TextRulesSchema {
    ellipsis: char,
    escape: char,
    first_col: usize,
    first_line: usize,
    hide: Vec<PatternSchema>,
    indent: Box<str>,
    joiner: char,
    markup: Vec<PatternSchema>,
    newline: char,
    negative_words: PatternSchema,
    sentence_ends: Box<str>,
    word: PatternSchema,
}

impl TextRulesSchema {
    pub(crate) fn into_text_rules(self) -> TextRuleSet {
        TextRuleSet {
            ellipsis: self.ellipsis,
            escape: self.escape,
            first_col: self.first_col,
            first_line: self.first_line,
            hide: self
                .hide
                .into_iter()
                .map(PatternSchema::into_pattern)
                .collect(),
            indent: Str::from(self.indent),
            joiner: self.joiner,
            markup: self
                .markup
                .into_iter()
                .map(PatternSchema::into_pattern)
                .collect(),
            newline: self.newline,
            negative_words: self.negative_words.into_pattern(),
            sentence_ends: Str::from(self.sentence_ends),
            word: self.word.into_pattern(),
        }
    }
}
