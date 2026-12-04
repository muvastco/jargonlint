use crate::infra::languages::ArboriumParser;
use crate::infra::parsers::Parsers;
use crate::models::{SpanKind, SyntaxRules};

#[derive(Debug)]
pub enum Parser {
    Arborium(ArboriumParser),
}

impl Parser {
    const BUILDERS: &[fn() -> Option<Self>] = &[];

    pub fn for_language(language: &str, rules: &SyntaxRules, oracle: bool) -> Option<Self> {
        let own = rules
            .parsers
            .iter()
            .position(|name| name.as_ref() == language)
            .and_then(|index| Self::BUILDERS.get(index))
            .filter(|_build| !oracle);
        own.map_or_else(
            || ArboriumParser::for_language(language).map(Self::Arborium),
            |build| build(),
        )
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
