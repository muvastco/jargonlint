use crate::infra::languages::{Lexer, OwnParser};
use crate::infra::parsers::Parsers;
use crate::models::{QueryToken, SpanKind, SyntaxRules};

#[derive(Debug)]
pub struct QueryParser {
    lexer: Lexer,
}

impl QueryParser {
    pub const TOKENS: &[QueryToken] = &[
        QueryToken::Comment,
        QueryToken::Identifier,
        QueryToken::Keyword,
        QueryToken::Quoted,
    ];

    const fn kind(token: QueryToken) -> Option<SpanKind> {
        match token {
            QueryToken::Comment => Some(SpanKind::Comment),
            QueryToken::Identifier => Some(SpanKind::Name),
            QueryToken::Quoted => Some(SpanKind::Quoted),
            QueryToken::Keyword => None,
        }
    }

    pub fn new() -> Option<Box<Self>> {
        Lexer::new(include_str!("../../../assets/parsers/query.toml"))
            .map(|lexer| Box::new(Self { lexer }))
    }
}

impl OwnParser for QueryParser {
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
