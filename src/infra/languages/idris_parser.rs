use crate::infra::languages::Lexer;
use crate::infra::parsers::Parsers;
use crate::models::{IdrisToken, SpanKind, SyntaxRules};

#[derive(Debug)]
pub struct IdrisParser {
    lexer: Lexer,
}

impl IdrisParser {
    pub const TOKENS: &[IdrisToken] = &[
        IdrisToken::Comment,
        IdrisToken::Identifier,
        IdrisToken::Keyword,
        IdrisToken::Quoted,
    ];

    const fn kind(token: IdrisToken) -> Option<SpanKind> {
        match token {
            IdrisToken::Comment => Some(SpanKind::Comment),
            IdrisToken::Identifier => Some(SpanKind::Name),
            IdrisToken::Quoted => Some(SpanKind::Quoted),
            IdrisToken::Keyword => None,
        }
    }

    pub const fn lexer(&self) -> &Lexer {
        &self.lexer
    }

    pub fn marks(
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

    pub fn new() -> Option<Box<Self>> {
        Lexer::new(include_str!("../../../assets/parsers/idris.toml"))
            .map(|lexer| Box::new(Self { lexer }))
    }
}
