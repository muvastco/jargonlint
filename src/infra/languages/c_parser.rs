use crate::infra::languages::{Lexer, OwnParser};
use crate::infra::parsers::Parsers;
use crate::models::{CToken, SpanKind, SyntaxRules};

#[derive(Debug)]
pub struct CParser {
    lexer: Lexer,
}

impl CParser {
    pub const TOKENS: &[CToken] = &[
        CToken::Comment,
        CToken::Identifier,
        CToken::Keyword,
        CToken::Quoted,
    ];

    const fn kind(token: CToken) -> Option<SpanKind> {
        match token {
            CToken::Comment => Some(SpanKind::Comment),
            CToken::Identifier => Some(SpanKind::Name),
            CToken::Quoted => Some(SpanKind::Quoted),
            CToken::Keyword => None,
        }
    }

    pub fn new() -> Option<Box<Self>> {
        Lexer::new(include_str!("../../../assets/parsers/c.toml"))
            .map(|lexer| Box::new(Self { lexer }))
    }
}

impl OwnParser for CParser {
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
