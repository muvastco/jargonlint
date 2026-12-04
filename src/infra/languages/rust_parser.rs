use crate::infra::languages::{Lexer, OwnParser};
use crate::infra::parsers::Parsers;
use crate::models::{RustToken, SpanKind, SyntaxRules};

#[derive(Debug)]
pub struct RustParser {
    lexer: Lexer,
}

impl RustParser {
    pub const TOKENS: &[RustToken] = &[
        RustToken::Comment,
        RustToken::Identifier,
        RustToken::Keyword,
        RustToken::Quoted,
    ];

    const fn kind(token: RustToken) -> Option<SpanKind> {
        match token {
            RustToken::Comment => Some(SpanKind::Comment),
            RustToken::Identifier => Some(SpanKind::Name),
            RustToken::Quoted => Some(SpanKind::Quoted),
            RustToken::Keyword => None,
        }
    }

    pub fn new() -> Option<Box<Self>> {
        Lexer::new(include_str!("../../../assets/parsers/rust.toml"))
            .map(|lexer| Box::new(Self { lexer }))
    }
}

impl OwnParser for RustParser {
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
