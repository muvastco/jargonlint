use crate::infra::languages::Lexer;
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
        Lexer::new(include_str!("../../../assets/parsers/ninja.toml"))
            .map(|lexer| Box::new(Self { lexer }))
    }
}
