use std::collections::HashMap;

use serde::Deserialize;

use crate::infra::pattern_schema::PatternSchema;
use crate::infra::span_kind_schema::SpanKindSchema;
use crate::models::{Str, SyntaxRules};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct SyntaxRulesSchema {
    captures: HashMap<Box<str>, SpanKindSchema>,
    depth: usize,
    files: HashMap<Box<str>, Box<str>>,
    ignore: Vec<Box<str>>,
    member: Box<str>,
    newline: Box<str>,
    parsers: Vec<Box<str>>,
    shebang: Box<str>,
    split: char,
    word: PatternSchema,
}

impl SyntaxRulesSchema {
    pub(crate) fn into_syntax_rules(self) -> SyntaxRules {
        SyntaxRules {
            captures: self
                .captures
                .into_iter()
                .map(|(key, value)| (Str::from(key), value.into_span_kind()))
                .collect(),
            depth: self.depth,
            files: self
                .files
                .into_iter()
                .map(|(key, value)| (Str::lowercase(&key), Str::from(value)))
                .collect(),
            ignore: self.ignore.into_iter().map(Str::from).collect(),
            member: Str::from(self.member),
            newline: Str::from(self.newline),
            parsers: self.parsers.into_iter().map(Str::from).collect(),
            shebang: Str::from(self.shebang),
            split: self.split,
            word: self.word.into_pattern(),
        }
    }
}
