use crate::infra::languages::Lexer;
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
        Lexer::new(include_str!("../../../assets/parsers/query.toml"))
            .map(|lexer| Box::new(Self { lexer }))
    }
}
