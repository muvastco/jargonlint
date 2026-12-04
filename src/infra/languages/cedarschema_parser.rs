use crate::infra::languages::{Lexer, OwnParser};
use crate::infra::parsers::Parsers;
use crate::models::{CedarschemaToken, SpanKind, SyntaxRules};

#[derive(Debug)]
pub struct CedarschemaParser {
    lexer: Lexer,
}

impl CedarschemaParser {
    pub const TOKENS: &[CedarschemaToken] = &[
        CedarschemaToken::Comment,
        CedarschemaToken::Identifier,
        CedarschemaToken::Keyword,
        CedarschemaToken::Quoted,
    ];

    const fn kind(token: CedarschemaToken) -> Option<SpanKind> {
        match token {
            CedarschemaToken::Comment => Some(SpanKind::Comment),
            CedarschemaToken::Identifier => Some(SpanKind::Name),
            CedarschemaToken::Quoted => Some(SpanKind::Quoted),
            CedarschemaToken::Keyword => None,
        }
    }

    pub fn new() -> Option<Box<Self>> {
        Lexer::new(include_str!("../../../assets/parsers/cedarschema.toml"))
            .map(|lexer| Box::new(Self { lexer }))
    }
}

impl OwnParser for CedarschemaParser {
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
