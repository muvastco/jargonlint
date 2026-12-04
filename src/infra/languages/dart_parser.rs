use crate::infra::languages::{Lexer, OwnParser};
use crate::infra::parsers::Parsers;
use crate::models::{DartToken, SpanKind, SyntaxRules};

#[derive(Debug)]
pub struct DartParser {
    lexer: Lexer,
}

impl DartParser {
    pub const TOKENS: &[DartToken] = &[
        DartToken::Comment,
        DartToken::Identifier,
        DartToken::Keyword,
        DartToken::Quoted,
    ];

    const fn kind(token: DartToken) -> Option<SpanKind> {
        match token {
            DartToken::Comment => Some(SpanKind::Comment),
            DartToken::Identifier => Some(SpanKind::Name),
            DartToken::Quoted => Some(SpanKind::Quoted),
            DartToken::Keyword => None,
        }
    }

    pub fn new() -> Option<Box<Self>> {
        Lexer::new(include_str!("../../../assets/parsers/dart.toml"))
            .map(|lexer| Box::new(Self { lexer }))
    }
}

impl OwnParser for DartParser {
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
