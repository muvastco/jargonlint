use crate::infra::languages::{Lexer, OwnParser};
use crate::infra::parsers::Parsers;
use crate::models::{DToken, SpanKind, SyntaxRules};

#[derive(Debug)]
pub struct DParser {
    lexer: Lexer,
}

impl DParser {
    pub const TOKENS: &[DToken] = &[
        DToken::Comment,
        DToken::Identifier,
        DToken::Keyword,
        DToken::Quoted,
    ];

    const fn kind(token: DToken) -> Option<SpanKind> {
        match token {
            DToken::Comment => Some(SpanKind::Comment),
            DToken::Identifier => Some(SpanKind::Name),
            DToken::Quoted => Some(SpanKind::Quoted),
            DToken::Keyword => None,
        }
    }

    pub fn new() -> Option<Box<Self>> {
        Lexer::new(include_str!("../../../assets/parsers/d.toml"))
            .map(|lexer| Box::new(Self { lexer }))
    }
}

impl OwnParser for DParser {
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
