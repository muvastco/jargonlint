use crate::infra::languages::{Lexer, OwnParser};
use crate::infra::parsers::Parsers;
use crate::models::{OdinToken, SpanKind, SyntaxRules};

#[derive(Debug)]
pub struct OdinParser {
    lexer: Lexer,
}

impl OdinParser {
    pub const TOKENS: &[OdinToken] = &[
        OdinToken::Comment,
        OdinToken::Identifier,
        OdinToken::Keyword,
        OdinToken::Quoted,
    ];

    const fn kind(token: OdinToken) -> Option<SpanKind> {
        match token {
            OdinToken::Comment => Some(SpanKind::Comment),
            OdinToken::Identifier => Some(SpanKind::Name),
            OdinToken::Quoted => Some(SpanKind::Quoted),
            OdinToken::Keyword => None,
        }
    }

    pub fn new() -> Option<Box<Self>> {
        Lexer::new(include_str!("../../../assets/parsers/odin.toml"))
            .map(|lexer| Box::new(Self { lexer }))
    }
}

impl OwnParser for OdinParser {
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
