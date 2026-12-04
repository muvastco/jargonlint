use crate::infra::languages::{Lexer, OwnParser};
use crate::infra::parsers::Parsers;
use crate::models::{SolidityToken, SpanKind, SyntaxRules};

#[derive(Debug)]
pub struct SolidityParser {
    lexer: Lexer,
}

impl SolidityParser {
    pub const TOKENS: &[SolidityToken] = &[
        SolidityToken::Comment,
        SolidityToken::Identifier,
        SolidityToken::Keyword,
        SolidityToken::Quoted,
    ];

    const fn kind(token: SolidityToken) -> Option<SpanKind> {
        match token {
            SolidityToken::Comment => Some(SpanKind::Comment),
            SolidityToken::Identifier => Some(SpanKind::Name),
            SolidityToken::Quoted => Some(SpanKind::Quoted),
            SolidityToken::Keyword => None,
        }
    }

    pub fn new() -> Option<Box<Self>> {
        Lexer::new(include_str!("../../../assets/parsers/solidity.toml"))
            .map(|lexer| Box::new(Self { lexer }))
    }
}

impl OwnParser for SolidityParser {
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
