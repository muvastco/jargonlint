use crate::infra::languages::Lexer;
use crate::infra::parsers::Parsers;
use crate::models::{JustToken, SpanKind, SyntaxRules};

#[derive(Debug)]
pub struct JustParser {
    lexer: Lexer,
}

impl JustParser {
    pub const TOKENS: &[JustToken] = &[
        JustToken::Comment,
        JustToken::Identifier,
        JustToken::Keyword,
        JustToken::Quoted,
    ];

    const fn kind(token: JustToken) -> Option<SpanKind> {
        match token {
            JustToken::Comment => Some(SpanKind::Comment),
            JustToken::Identifier => Some(SpanKind::Name),
            JustToken::Quoted => Some(SpanKind::Quoted),
            JustToken::Keyword => None,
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
        Lexer::new(include_str!("../../../assets/parsers/just.toml"))
            .map(|lexer| Box::new(Self { lexer }))
    }
}
