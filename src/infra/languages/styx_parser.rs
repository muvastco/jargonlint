use crate::infra::languages::{Lexer, OwnParser};
use crate::infra::parsers::Parsers;
use crate::models::{SpanKind, StyxToken, SyntaxRules};

#[derive(Debug)]
pub struct StyxParser {
    lexer: Lexer,
}

impl StyxParser {
    pub const TOKENS: &[StyxToken] = &[
        StyxToken::Comment,
        StyxToken::Identifier,
        StyxToken::Item,
        StyxToken::Keyword,
        StyxToken::Quoted,
    ];

    const fn kind(token: StyxToken) -> Option<SpanKind> {
        match token {
            StyxToken::Comment => Some(SpanKind::Comment),
            StyxToken::Identifier => Some(SpanKind::Name),
            StyxToken::Item | StyxToken::Quoted => Some(SpanKind::Quoted),
            StyxToken::Keyword => None,
        }
    }

    pub fn new() -> Option<Box<Self>> {
        Lexer::new(include_str!("../../../assets/parsers/styx.toml"))
            .map(|lexer| Box::new(Self { lexer }))
    }
}

impl OwnParser for StyxParser {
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
