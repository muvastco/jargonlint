use crate::infra::languages::{Lexer, OwnParser};
use crate::infra::parsers::Parsers;
use crate::models::{RonToken, SpanKind, SyntaxRules};

#[derive(Debug)]
pub struct RonParser {
    lexer: Lexer,
}

impl RonParser {
    pub const TOKENS: &[RonToken] = &[
        RonToken::Comment,
        RonToken::Field,
        RonToken::Identifier,
        RonToken::Keyword,
        RonToken::Quoted,
    ];

    const fn kind(token: RonToken) -> Option<SpanKind> {
        match token {
            RonToken::Comment => Some(SpanKind::Comment),
            RonToken::Identifier => Some(SpanKind::Name),
            RonToken::Quoted => Some(SpanKind::Quoted),
            RonToken::Field | RonToken::Keyword => None,
        }
    }

    pub fn new() -> Option<Box<Self>> {
        Lexer::new(include_str!("../../../assets/parsers/ron.toml"))
            .map(|lexer| Box::new(Self { lexer }))
    }
}

impl OwnParser for RonParser {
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
