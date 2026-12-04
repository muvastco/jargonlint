use crate::infra::languages::Lexer;
use crate::infra::parsers::Parsers;
use crate::models::{SpanKind, SqlToken, SyntaxRules};

#[derive(Debug)]
pub struct SqlParser {
    lexer: Lexer,
}

impl SqlParser {
    pub const TOKENS: &[SqlToken] = &[
        SqlToken::Comment,
        SqlToken::Identifier,
        SqlToken::Keyword,
        SqlToken::Quoted,
    ];

    const fn kind(token: SqlToken) -> Option<SpanKind> {
        match token {
            SqlToken::Comment => Some(SpanKind::Comment),
            SqlToken::Identifier => Some(SpanKind::Name),
            SqlToken::Quoted => Some(SpanKind::Quoted),
            SqlToken::Keyword => None,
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
        Lexer::new(include_str!("../../../assets/parsers/sql.toml"))
            .map(|lexer| Box::new(Self { lexer }))
    }
}
