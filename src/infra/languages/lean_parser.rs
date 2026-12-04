use crate::infra::languages::{Lexer, OwnParser};
use crate::infra::parsers::Parsers;
use crate::models::{LeanToken, SpanKind, SyntaxRules};

#[derive(Debug)]
pub struct LeanParser {
    lexer: Lexer,
}

impl LeanParser {
    pub const TOKENS: &[LeanToken] = &[
        LeanToken::Comment,
        LeanToken::Identifier,
        LeanToken::Keyword,
        LeanToken::Quoted,
    ];

    const fn kind(token: LeanToken) -> Option<SpanKind> {
        match token {
            LeanToken::Comment => Some(SpanKind::Comment),
            LeanToken::Identifier => Some(SpanKind::Name),
            LeanToken::Quoted => Some(SpanKind::Quoted),
            LeanToken::Keyword => None,
        }
    }

    pub fn new() -> Option<Box<Self>> {
        Lexer::new(include_str!("../../../assets/parsers/lean.toml"))
            .map(|lexer| Box::new(Self { lexer }))
    }
}

impl OwnParser for LeanParser {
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
