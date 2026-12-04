use crate::infra::languages::{Lexer, OwnParser};
use crate::infra::parsers::Parsers;
use crate::models::{HlslToken, SpanKind, SyntaxRules};

#[derive(Debug)]
pub struct HlslParser {
    lexer: Lexer,
}

impl HlslParser {
    pub const TOKENS: &[HlslToken] = &[
        HlslToken::Comment,
        HlslToken::Identifier,
        HlslToken::Keyword,
        HlslToken::Quoted,
    ];

    const fn kind(token: HlslToken) -> Option<SpanKind> {
        match token {
            HlslToken::Comment => Some(SpanKind::Comment),
            HlslToken::Identifier => Some(SpanKind::Name),
            HlslToken::Quoted => Some(SpanKind::Quoted),
            HlslToken::Keyword => None,
        }
    }

    pub fn new() -> Option<Box<Self>> {
        Lexer::new(include_str!("../../../assets/parsers/hlsl.toml"))
            .map(|lexer| Box::new(Self { lexer }))
    }
}

impl OwnParser for HlslParser {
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
