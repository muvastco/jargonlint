use crate::infra::languages::{Lexer, OwnParser};
use crate::infra::parsers::Parsers;
use crate::models::{FluentToken, SpanKind, SyntaxRules};

#[derive(Debug)]
pub struct FluentParser {
    lexer: Lexer,
}

impl FluentParser {
    pub const TOKENS: &[FluentToken] = &[
        FluentToken::Comment,
        FluentToken::Identifier,
        FluentToken::Keyword,
        FluentToken::Quoted,
    ];

    const fn kind(token: FluentToken) -> Option<SpanKind> {
        match token {
            FluentToken::Comment => Some(SpanKind::Comment),
            FluentToken::Identifier => Some(SpanKind::Name),
            FluentToken::Quoted => Some(SpanKind::Quoted),
            FluentToken::Keyword => None,
        }
    }

    pub fn new() -> Option<Box<Self>> {
        Lexer::new(include_str!("../../../assets/parsers/fluent.toml"))
            .map(|lexer| Box::new(Self { lexer }))
    }
}

impl OwnParser for FluentParser {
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
