use crate::infra::languages::{Lexer, OwnParser};
use crate::infra::parsers::Parsers;
use crate::models::{GleamToken, SpanKind, SyntaxRules};

#[derive(Debug)]
pub struct GleamParser {
    lexer: Lexer,
}

impl GleamParser {
    pub const TOKENS: &[GleamToken] = &[
        GleamToken::Comment,
        GleamToken::Identifier,
        GleamToken::Keyword,
        GleamToken::Quoted,
    ];

    const fn kind(token: GleamToken) -> Option<SpanKind> {
        match token {
            GleamToken::Comment => Some(SpanKind::Comment),
            GleamToken::Identifier => Some(SpanKind::Name),
            GleamToken::Quoted => Some(SpanKind::Quoted),
            GleamToken::Keyword => None,
        }
    }

    pub fn new() -> Option<Box<Self>> {
        Lexer::new(include_str!("../../../assets/parsers/gleam.toml"))
            .map(|lexer| Box::new(Self { lexer }))
    }
}

impl OwnParser for GleamParser {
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
