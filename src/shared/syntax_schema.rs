use crate::model::Syntax;
use crate::model::SyntaxRuleSet;
use crate::shared::Str;
use crate::shared::sniff_schema::SniffSchema;
use crate::shared::span_kind_schema::SpanKindSchema;
use serde::Deserialize;
use std::collections::HashMap;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct SyntaxSchema<Parser> {
    check: Vec<SpanKindSchema>,
    gap_kinds: Vec<SpanKindSchema>,
    grade: Vec<SpanKindSchema>,
    join: Vec<SpanKindSchema>,
    default: Box<str>,
    depth: usize,
    files: HashMap<Box<str>, Box<str>>,
    nesting: usize,
    newline: Box<str>,
    parser: Parser,
    parsers: HashMap<Box<str>, Parser>,
    shebang: Box<str>,
    #[serde(default)]
    sniff: HashMap<Box<str>, Vec<SniffSchema>>,
}

impl<Parser> SyntaxSchema<Parser> {
    pub(crate) fn into_syntax(self, text: fn(&Parser) -> Option<Str>) -> (Syntax, SyntaxRuleSet) {
        let rules = {
            SyntaxRuleSet {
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
                            tests.into_iter().map(SniffSchema::into_sniff).collect(),
                        )
                    })
                    .collect(),
            }
        };
        let config = {
            let kinds = |kinds: Vec<SpanKindSchema>| {
                kinds
                    .into_iter()
                    .map(SpanKindSchema::into_span_kind)
                    .collect()
            };
            Syntax {
                check: kinds(self.check),
                gap_kinds: kinds(self.gap_kinds),
                grade: kinds(self.grade),
                join: kinds(self.join),
            }
        };
        (config, rules)
    }
}
