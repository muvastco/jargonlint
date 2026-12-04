use crate::infra::languages::{Lexer, OwnParser};
use crate::infra::parsers::Parsers;
use crate::models::{BashToken, SpanKind, SyntaxRules};

#[derive(Debug)]
pub struct BashParser {
    lexer: Lexer,
}

impl BashParser {
    pub const TOKENS: &[BashToken] = &[
        BashToken::Comment,
        BashToken::Identifier,
        BashToken::Keyword,
        BashToken::Quoted,
    ];

    const fn kind(token: BashToken) -> Option<SpanKind> {
        match token {
            BashToken::Comment => Some(SpanKind::Comment),
            BashToken::Identifier => Some(SpanKind::Name),
            BashToken::Quoted => Some(SpanKind::Quoted),
            BashToken::Keyword => None,
        }
    }

    pub fn new() -> Option<Box<Self>> {
        Lexer::new(include_str!("../../../assets/parsers/bash.toml"))
            .map(|lexer| Box::new(Self { lexer }))
    }
}

impl OwnParser for BashParser {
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
