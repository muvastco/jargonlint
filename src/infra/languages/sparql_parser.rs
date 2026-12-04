use crate::infra::languages::{Lexer, OwnParser};
use crate::infra::parsers::Parsers;
use crate::models::{SpanKind, SparqlToken, SyntaxRules};

#[derive(Debug)]
pub struct SparqlParser {
    lexer: Lexer,
}

impl SparqlParser {
    pub const TOKENS: &[SparqlToken] = &[
        SparqlToken::Comment,
        SparqlToken::Identifier,
        SparqlToken::Keyword,
        SparqlToken::Quoted,
    ];

    const fn kind(token: SparqlToken) -> Option<SpanKind> {
        match token {
            SparqlToken::Comment => Some(SpanKind::Comment),
            SparqlToken::Identifier => Some(SpanKind::Name),
            SparqlToken::Quoted => Some(SpanKind::Quoted),
            SparqlToken::Keyword => None,
        }
    }

    pub fn new() -> Option<Box<Self>> {
        Lexer::new(include_str!("../../../assets/parsers/sparql.toml"))
            .map(|lexer| Box::new(Self { lexer }))
    }
}

impl OwnParser for SparqlParser {
    fn lexer(&self) -> &Lexer {
        &self.lexer
    }

    fn marks(
        &self,
        parsers: &Parsers,
        text: &str,
        rules: &SyntaxRules,
        marks: &mut [Option<SpanKind>],
        depth: usize,
    ) -> Option<()> {
        self.lexer
            .marks(parsers, text, rules, marks, depth, |index| {
                Self::TOKENS.get(index).copied().and_then(Self::kind)
            })
    }

    fn tokens(&self) -> usize {
        Self::TOKENS.len()
    }
}
