use crate::infra::languages::{Lexer, OwnParser};
use crate::infra::parsers::Parsers;
use crate::models::{GlslToken, SpanKind, SyntaxRules};

#[derive(Debug)]
pub struct GlslParser {
    lexer: Lexer,
}

impl GlslParser {
    pub const TOKENS: &[GlslToken] = &[
        GlslToken::Comment,
        GlslToken::Identifier,
        GlslToken::Keyword,
        GlslToken::Quoted,
    ];

    const fn kind(token: GlslToken) -> Option<SpanKind> {
        match token {
            GlslToken::Comment => Some(SpanKind::Comment),
            GlslToken::Identifier => Some(SpanKind::Name),
            GlslToken::Quoted => Some(SpanKind::Quoted),
            GlslToken::Keyword => None,
        }
    }

    pub fn new() -> Option<Box<Self>> {
        Lexer::new(include_str!("../../../assets/parsers/glsl.toml"))
            .map(|lexer| Box::new(Self { lexer }))
    }
}

impl OwnParser for GlslParser {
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
