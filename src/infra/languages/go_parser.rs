use crate::infra::languages::{Lexer, OwnParser};
use crate::infra::parsers::Parsers;
use crate::models::{GoToken, SpanKind, SyntaxRules};

#[derive(Debug)]
pub struct GoParser {
    lexer: Lexer,
}

impl GoParser {
    pub const TOKENS: &[GoToken] = &[
        GoToken::Comment,
        GoToken::Identifier,
        GoToken::Keyword,
        GoToken::Quoted,
    ];

    const fn kind(token: GoToken) -> Option<SpanKind> {
        match token {
            GoToken::Comment => Some(SpanKind::Comment),
            GoToken::Identifier => Some(SpanKind::Name),
            GoToken::Quoted => Some(SpanKind::Quoted),
            GoToken::Keyword => None,
        }
    }

    pub fn new() -> Option<Box<Self>> {
        Lexer::new(include_str!("../../../assets/parsers/go.toml"))
            .map(|lexer| Box::new(Self { lexer }))
    }
}

impl OwnParser for GoParser {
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
