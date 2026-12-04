use crate::infra::languages::Lexer;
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
        Lexer::new(include_str!("../../../assets/parsers/awk.toml"))
            .map(|lexer| Box::new(Self { lexer }))
    }
}
