use crate::infra::languages::{Lexer, OwnParser};
use crate::infra::parsers::Parsers;
use crate::models::{SchemeToken, SpanKind, SyntaxRules};

#[derive(Debug)]
pub struct SchemeParser {
    lexer: Lexer,
}

impl SchemeParser {
    pub const TOKENS: &[SchemeToken] = &[
        SchemeToken::Comment,
        SchemeToken::Identifier,
        SchemeToken::Keyword,
        SchemeToken::Name,
        SchemeToken::Quoted,
    ];

    const fn kind(token: SchemeToken) -> Option<SpanKind> {
        match token {
            SchemeToken::Comment => Some(SpanKind::Comment),
            SchemeToken::Identifier | SchemeToken::Name => Some(SpanKind::Name),
            SchemeToken::Quoted => Some(SpanKind::Quoted),
            SchemeToken::Keyword => None,
        }
    }

    pub fn new() -> Option<Box<Self>> {
        Lexer::new(include_str!("../../../assets/parsers/scheme.toml"))
            .map(|lexer| Box::new(Self { lexer }))
    }
}

impl OwnParser for SchemeParser {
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
