use std::collections::HashMap;

use serde::Deserialize;

use crate::infra::pattern_schema::PatternSchema;
use crate::models::{Str, SyntaxRules};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct SyntaxRulesSchema {
    depth: usize,
    files: HashMap<Box<str>, Box<str>>,
    member: Box<str>,
    newline: Box<str>,
    parsers: Vec<Box<str>>,
    shebang: Box<str>,
    word: PatternSchema,
}

impl SyntaxRulesSchema {
    pub(crate) fn into_syntax_rules(self) -> SyntaxRules {
        SyntaxRules {
            depth: self.depth,
            files: self
                .files
                .into_iter()
                .map(|(key, value)| (Str::lowercase(&key), Str::from(value)))
                .collect(),
            member: Str::from(self.member),
            newline: Str::from(self.newline),
            parsers: self.parsers.into_iter().map(Str::from).collect(),
            shebang: Str::from(self.shebang),
            word: self.word.into_pattern(),
        }
    }
}
