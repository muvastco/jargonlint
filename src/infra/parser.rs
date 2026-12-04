use crate::infra::languages::ArboriumParser;

use crate::infra::parsers::Parsers;
use crate::models::{SpanKind, SyntaxRules};

#[derive(Debug)]
pub enum Parser {
    Arborium(ArboriumParser),
}

impl Parser {
    pub fn for_language(language: &str) -> Option<Self> {
        ArboriumParser::for_language(language).map(Self::Arborium)
    }

    pub fn marks(
        &self,
        parsers: &Parsers,
        text: &str,
        rules: &SyntaxRules,
        marks: &mut [Option<SpanKind>],
        depth: usize,
    ) -> Option<()> {
        match self {
            Self::Arborium(parser) => parser.marks(parsers, text, rules, marks, depth),
        }
    }
}
