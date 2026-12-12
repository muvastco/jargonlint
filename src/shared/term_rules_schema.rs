use serde::Deserialize;

use crate::model::TermRuleSet;
use crate::shared::Str;
use crate::shared::field_rules_schema::FieldRulesSchema;
use crate::shared::pattern_schema::PatternSchema;
use crate::shared::section_rules_schema::SectionRulesSchema;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct TermRulesSchema {
    consistent_letters: Box<str>,
    consistent_pos: Box<str>,
    fields: Vec<FieldRulesSchema>,
    max_consistent: usize,
    max_heading_words: usize,
    max_line_gap: usize,
    min_code: usize,
    min_siblings: usize,
    min_word: usize,
    nested: PatternSchema,
    pascal: PatternSchema,
    roles: Vec<Box<str>>,
    sections: Vec<SectionRulesSchema>,
    share: usize,
    stop: Vec<Box<str>>,
    suffixes: Vec<(Box<str>, Box<str>)>,
    title_skip: PatternSchema,
}

impl TermRulesSchema {
    pub(crate) fn into_term_rules(self) -> TermRuleSet {
        TermRuleSet {
            consistent_letters: Str::from(self.consistent_letters),
            consistent_pos: Str::from(self.consistent_pos),
            fields: self
                .fields
                .into_iter()
                .map(FieldRulesSchema::into_field_rule)
                .collect(),
            max_consistent: self.max_consistent,
            max_heading_words: self.max_heading_words,
            max_line_gap: self.max_line_gap,
            min_code: self.min_code,
            min_siblings: self.min_siblings,
            min_word: self.min_word,
            nested: self.nested.0,
            pascal: self.pascal.0,
            roles: self.roles.into_iter().map(Str::from).collect(),
            sections: self
                .sections
                .into_iter()
                .map(SectionRulesSchema::into_section_rule)
                .collect(),
            share: self.share,
            stop: self.stop.into_iter().map(Str::from).collect(),
            suffixes: self
                .suffixes
                .into_iter()
                .map(|(end, base)| (Str::from(end), Str::from(base)))
                .collect(),
            title_skip: self.title_skip.0,
        }
    }
}
