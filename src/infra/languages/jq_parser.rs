use crate::infra::languages::{Lexer, OwnParser};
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

    pub fn new() -> Option<Box<Self>> {
        Lexer::new(include_str!("../../../assets/parsers/jq.toml"))
            .map(|lexer| Box::new(Self { lexer }))
    }
}

impl OwnParser for JqParser {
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
