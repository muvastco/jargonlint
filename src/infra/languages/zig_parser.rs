use crate::infra::languages::Lexer;
use crate::infra::parsers::Parsers;
use crate::models::{SpanKind, SyntaxRules, ZigToken};

#[derive(Debug)]
pub struct ZigParser {
    lexer: Lexer,
}

impl ZigParser {
    pub const TOKENS: &[ZigToken] = &[
        ZigToken::Comment,
        ZigToken::Identifier,
        ZigToken::Keyword,
        ZigToken::Quoted,
    ];

    const fn kind(token: ZigToken) -> Option<SpanKind> {
        match token {
            ZigToken::Comment => Some(SpanKind::Comment),
            ZigToken::Identifier => Some(SpanKind::Name),
            ZigToken::Quoted => Some(SpanKind::Quoted),
            ZigToken::Keyword => None,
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
        Lexer::new(include_str!("../../../assets/parsers/zig.toml"))
            .map(|lexer| Box::new(Self { lexer }))
    }
}
