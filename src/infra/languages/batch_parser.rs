use crate::infra::languages::{Lexer, OwnParser};
use crate::infra::parsers::Parsers;
use crate::models::{BatchToken, SpanKind, SyntaxRules};

#[derive(Debug)]
pub struct BatchParser {
    lexer: Lexer,
}

impl BatchParser {
    pub const TOKENS: &[BatchToken] = &[
        BatchToken::Comment,
        BatchToken::Identifier,
        BatchToken::Keyword,
        BatchToken::Quoted,
    ];

    const fn kind(token: BatchToken) -> Option<SpanKind> {
        match token {
            BatchToken::Comment => Some(SpanKind::Comment),
            BatchToken::Identifier => Some(SpanKind::Name),
            BatchToken::Quoted => Some(SpanKind::Quoted),
            BatchToken::Keyword => None,
        }
    }

    pub fn new() -> Option<Box<Self>> {
        Lexer::new(include_str!("../../../assets/parsers/batch.toml"))
            .map(|lexer| Box::new(Self { lexer }))
    }
}

impl OwnParser for BatchParser {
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
