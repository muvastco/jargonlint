use crate::infra::languages::{Lexer, OwnParser};
use crate::infra::parsers::Parsers;
use crate::models::{NinjaToken, SpanKind, SyntaxRules};

#[derive(Debug)]
pub struct NinjaParser {
    lexer: Lexer,
}

impl NinjaParser {
    pub const TOKENS: &[NinjaToken] = &[
        NinjaToken::Comment,
        NinjaToken::Escape,
        NinjaToken::Identifier,
        NinjaToken::Keyword,
        NinjaToken::Name,
    ];

    const fn kind(token: NinjaToken) -> Option<SpanKind> {
        match token {
            NinjaToken::Comment => Some(SpanKind::Comment),
            NinjaToken::Identifier => Some(SpanKind::Quoted),
            NinjaToken::Name => Some(SpanKind::Name),
            NinjaToken::Escape | NinjaToken::Keyword => None,
        }
    }

    pub fn new() -> Option<Box<Self>> {
        Lexer::new(include_str!("../../../assets/parsers/ninja.toml"))
            .map(|lexer| Box::new(Self { lexer }))
    }
}

impl OwnParser for NinjaParser {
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
