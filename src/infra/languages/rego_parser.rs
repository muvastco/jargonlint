use crate::infra::languages::{Lexer, OwnParser};
use crate::infra::parsers::Parsers;
use crate::models::{RegoToken, SpanKind, SyntaxRules};

#[derive(Debug)]
pub struct RegoParser {
    lexer: Lexer,
}

impl RegoParser {
    pub const TOKENS: &[RegoToken] = &[
        RegoToken::Comment,
        RegoToken::Identifier,
        RegoToken::Keyword,
        RegoToken::Quoted,
    ];

    const fn kind(token: RegoToken) -> Option<SpanKind> {
        match token {
            RegoToken::Comment => Some(SpanKind::Comment),
            RegoToken::Identifier => Some(SpanKind::Name),
            RegoToken::Quoted => Some(SpanKind::Quoted),
            RegoToken::Keyword => None,
        }
    }

    pub fn new() -> Option<Box<Self>> {
        Lexer::new(include_str!("../../../assets/parsers/rego.toml"))
            .map(|lexer| Box::new(Self { lexer }))
    }
}

impl OwnParser for RegoParser {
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
