use crate::infra::languages::{Lexer, OwnParser};
use crate::infra::parsers::Parsers;
use crate::models::{RToken, SpanKind, SyntaxRules};

#[derive(Debug)]
pub struct RParser {
    lexer: Lexer,
}

impl RParser {
    pub const TOKENS: &[RToken] = &[
        RToken::Comment,
        RToken::Identifier,
        RToken::Keyword,
        RToken::Quoted,
    ];

    const fn kind(token: RToken) -> Option<SpanKind> {
        match token {
            RToken::Comment => Some(SpanKind::Comment),
            RToken::Identifier => Some(SpanKind::Name),
            RToken::Quoted => Some(SpanKind::Quoted),
            RToken::Keyword => None,
        }
    }

    pub fn new() -> Option<Box<Self>> {
        Lexer::new(include_str!("../../../assets/parsers/r.toml"))
            .map(|lexer| Box::new(Self { lexer }))
    }
}

impl OwnParser for RParser {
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
