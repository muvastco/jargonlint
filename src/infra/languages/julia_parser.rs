use crate::infra::languages::{Lexer, OwnParser};
use crate::infra::parsers::Parsers;
use crate::models::{JuliaToken, SpanKind, SyntaxRules};

#[derive(Debug)]
pub struct JuliaParser {
    lexer: Lexer,
}

impl JuliaParser {
    pub const TOKENS: &[JuliaToken] = &[
        JuliaToken::Comment,
        JuliaToken::Identifier,
        JuliaToken::Keyword,
        JuliaToken::Quoted,
    ];

    const fn kind(token: JuliaToken) -> Option<SpanKind> {
        match token {
            JuliaToken::Comment => Some(SpanKind::Comment),
            JuliaToken::Identifier => Some(SpanKind::Name),
            JuliaToken::Quoted => Some(SpanKind::Quoted),
            JuliaToken::Keyword => None,
        }
    }

    pub fn new() -> Option<Box<Self>> {
        Lexer::new(include_str!("../../../assets/parsers/julia.toml"))
            .map(|lexer| Box::new(Self { lexer }))
    }
}

impl OwnParser for JuliaParser {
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
