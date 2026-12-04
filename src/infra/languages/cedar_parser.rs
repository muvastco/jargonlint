use crate::infra::languages::Lexer;
use crate::infra::parsers::Parsers;
use crate::models::{CedarToken, SpanKind, SyntaxRules};

#[derive(Debug)]
pub struct CedarParser {
    lexer: Lexer,
}

impl CedarParser {
    pub const TOKENS: &[CedarToken] = &[
        CedarToken::Comment,
        CedarToken::Identifier,
        CedarToken::Keyword,
        CedarToken::Quoted,
    ];

    const fn kind(token: CedarToken) -> Option<SpanKind> {
        match token {
            CedarToken::Comment => Some(SpanKind::Comment),
            CedarToken::Identifier => Some(SpanKind::Name),
            CedarToken::Quoted => Some(SpanKind::Quoted),
            CedarToken::Keyword => None,
        }
    }

    pub const fn lexer(&self) -> &Lexer {
        &self.lexer
    }

    pub fn marks(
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

    pub fn new() -> Option<Box<Self>> {
        Lexer::new(include_str!("../../../assets/parsers/cedar.toml"))
            .map(|lexer| Box::new(Self { lexer }))
    }
}
