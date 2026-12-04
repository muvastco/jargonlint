use crate::infra::languages::Lexer;
use crate::infra::parsers::Parsers;
use crate::models::{JqToken, SpanKind, SyntaxRules};

#[derive(Debug)]
pub struct JqParser {
    lexer: Lexer,
}

impl JqParser {
    pub const TOKENS: &[JqToken] = &[
        JqToken::Comment,
        JqToken::Identifier,
        JqToken::Keyword,
        JqToken::Quoted,
    ];

    const fn kind(token: JqToken) -> Option<SpanKind> {
        match token {
            JqToken::Comment => Some(SpanKind::Comment),
            JqToken::Identifier => Some(SpanKind::Name),
            JqToken::Quoted => Some(SpanKind::Quoted),
            JqToken::Keyword => None,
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
        Lexer::new(include_str!("../../../assets/parsers/jq.toml"))
            .map(|lexer| Box::new(Self { lexer }))
    }
}
