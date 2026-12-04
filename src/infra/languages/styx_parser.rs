use crate::infra::languages::Lexer;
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
        Lexer::new(include_str!("../../../assets/parsers/styx.toml"))
            .map(|lexer| Box::new(Self { lexer }))
    }
}
