use crate::infra::languages::{Lexer, OwnParser};
use crate::infra::parsers::Parsers;
use crate::models::{RescriptToken, SpanKind, SyntaxRules};

#[derive(Debug)]
pub struct RescriptParser {
    lexer: Lexer,
}

impl RescriptParser {
    pub const TOKENS: &[RescriptToken] = &[
        RescriptToken::Comment,
        RescriptToken::Identifier,
        RescriptToken::Keyword,
        RescriptToken::Quoted,
    ];

    const fn kind(token: RescriptToken) -> Option<SpanKind> {
        match token {
            RescriptToken::Comment => Some(SpanKind::Comment),
            RescriptToken::Identifier => Some(SpanKind::Name),
            RescriptToken::Quoted => Some(SpanKind::Quoted),
            RescriptToken::Keyword => None,
        }
    }

    pub fn new() -> Option<Box<Self>> {
        Lexer::new(include_str!("../../../assets/parsers/rescript.toml"))
            .map(|lexer| Box::new(Self { lexer }))
    }
}

impl OwnParser for RescriptParser {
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
