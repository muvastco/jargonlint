use crate::infra::languages::{Lexer, OwnParser};
use crate::infra::parsers::Parsers;
use crate::models::{CmakeToken, SpanKind, SyntaxRules};

#[derive(Debug)]
pub struct CmakeParser {
    lexer: Lexer,
}

impl CmakeParser {
    pub const TOKENS: &[CmakeToken] = &[
        CmakeToken::Comment,
        CmakeToken::Identifier,
        CmakeToken::Keyword,
        CmakeToken::Quoted,
    ];

    const fn kind(token: CmakeToken) -> Option<SpanKind> {
        match token {
            CmakeToken::Comment => Some(SpanKind::Comment),
            CmakeToken::Identifier => Some(SpanKind::Name),
            CmakeToken::Quoted => Some(SpanKind::Quoted),
            CmakeToken::Keyword => None,
        }
    }

    pub fn new() -> Option<Box<Self>> {
        Lexer::new(include_str!("../../../assets/parsers/cmake.toml"))
            .map(|lexer| Box::new(Self { lexer }))
    }
}

impl OwnParser for CmakeParser {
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
