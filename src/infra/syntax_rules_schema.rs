use std::collections::HashMap;

use serde::Deserialize;

use crate::infra::pattern_schema::PatternSchema;
use crate::models::{Str, SyntaxRules};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct SyntaxRulesSchema<Parser> {
    default: Box<str>,
    depth: usize,
    files: HashMap<Box<str>, Box<str>>,
    nesting: usize,
    newline: Box<str>,
    parser: Parser,
    parsers: HashMap<Box<str>, Parser>,
    shebang: Box<str>,
    #[serde(default)]
    sniff: HashMap<Box<str>, Vec<(PatternSchema, Box<str>)>>,
}

impl<Parser> SyntaxRulesSchema<Parser> {
    pub(crate) fn into_syntax_rules(self, text: fn(&Parser) -> Option<Str>) -> SyntaxRules {
        SyntaxRules {
            default: Str::lowercase(&self.default),
            depth: self.depth,
            files: self
                .files
                .into_iter()
                .map(|(key, value)| (Str::lowercase(&key), Str::from(value)))
                .collect(),
            nesting: self.nesting,
            newline: Str::from(self.newline),
            parser: text(&self.parser),
            parsers: self
                .parsers
                .into_iter()
                .filter_map(|(name, parser)| Some((Str::from(name), text(&parser)?)))
                .collect(),
            shebang: Str::from(self.shebang),
            sniff: self
                .sniff
                .into_iter()
                .map(|(key, tests)| {
                    (
                        Str::lowercase(&key),
                        tests
                            .into_iter()
                            .map(|(find, parser)| (find.into_pattern(), Str::from(parser)))
                            .collect(),
                    )
                })
                .collect(),
        }
    }
}
