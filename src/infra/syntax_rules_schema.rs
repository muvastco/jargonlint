use std::collections::HashMap;

use serde::Deserialize;

use crate::infra::pattern_schema::PatternSchema;
use crate::models::{Str, SyntaxRules};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct SyntaxRulesSchema<Parser> {
    depth: usize,
    files: HashMap<Box<str>, Box<str>>,
    member: Box<str>,
    nesting: usize,
    newline: Box<str>,
    parsers: HashMap<Box<str>, Parser>,
    shebang: Box<str>,
    word: PatternSchema,
}

impl<Parser> SyntaxRulesSchema<Parser> {
    pub(crate) fn into_syntax_rules(self, text: fn(&Parser) -> Option<Str>) -> SyntaxRules {
        SyntaxRules {
            depth: self.depth,
            files: self
                .files
                .into_iter()
                .map(|(key, value)| (Str::lowercase(&key), Str::from(value)))
                .collect(),
            member: Str::from(self.member),
            nesting: self.nesting,
            newline: Str::from(self.newline),
            parsers: self
                .parsers
                .into_iter()
                .filter_map(|(name, parser)| Some((Str::from(name), text(&parser)?)))
                .collect(),
            shebang: Str::from(self.shebang),
            word: self.word.into_pattern(),
        }
    }
}
