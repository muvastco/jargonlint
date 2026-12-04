use crate::infra::languages::{Lexer, OwnParser};
use crate::infra::parsers::Parsers;
use crate::models::{JsdocToken, SpanKind, SyntaxRules};

#[derive(Debug)]
pub struct JsdocParser {
    lexer: Lexer,
}

impl JsdocParser {
    pub const TOKENS: &[JsdocToken] = &[
        JsdocToken::Identifier,
        JsdocToken::Keyword,
        JsdocToken::Name,
    ];

    const fn kind(token: JsdocToken) -> Option<SpanKind> {
        match token {
            JsdocToken::Identifier | JsdocToken::Name => Some(SpanKind::Name),
            JsdocToken::Keyword => None,
        }
    }

    pub fn new() -> Option<Box<Self>> {
        Lexer::new(include_str!("../../../assets/parsers/jsdoc.toml"))
            .map(|lexer| Box::new(Self { lexer }))
    }
}

impl OwnParser for JsdocParser {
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
