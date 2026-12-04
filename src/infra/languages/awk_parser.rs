use crate::infra::languages::{Lexer, OwnParser};
use crate::infra::parsers::Parsers;
use crate::models::{AwkToken, SpanKind, SyntaxRules};

#[derive(Debug)]
pub struct AwkParser {
    lexer: Lexer,
}

impl AwkParser {
    pub const TOKENS: &[AwkToken] = &[
        AwkToken::Comment,
        AwkToken::Identifier,
        AwkToken::Keyword,
        AwkToken::Quoted,
    ];

    const fn kind(token: AwkToken) -> Option<SpanKind> {
        match token {
            AwkToken::Comment => Some(SpanKind::Comment),
            AwkToken::Identifier => Some(SpanKind::Name),
            AwkToken::Quoted => Some(SpanKind::Quoted),
            AwkToken::Keyword => None,
        }
    }

    pub fn new() -> Option<Box<Self>> {
        Lexer::new(include_str!("../../../assets/parsers/awk.toml"))
            .map(|lexer| Box::new(Self { lexer }))
    }
}

impl OwnParser for AwkParser {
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
