use crate::infra::languages::{Lexer, OwnParser};
use crate::infra::parsers::Parsers;
use crate::models::{MesonToken, SpanKind, SyntaxRules};

#[derive(Debug)]
pub struct MesonParser {
    lexer: Lexer,
}

impl MesonParser {
    pub const TOKENS: &[MesonToken] = &[
        MesonToken::Comment,
        MesonToken::Identifier,
        MesonToken::Keyword,
        MesonToken::Quoted,
    ];

    const fn kind(token: MesonToken) -> Option<SpanKind> {
        match token {
            MesonToken::Comment => Some(SpanKind::Comment),
            MesonToken::Identifier => Some(SpanKind::Name),
            MesonToken::Quoted => Some(SpanKind::Quoted),
            MesonToken::Keyword => None,
        }
    }

    pub fn new() -> Option<Box<Self>> {
        Lexer::new(include_str!("../../../assets/parsers/meson.toml"))
            .map(|lexer| Box::new(Self { lexer }))
    }
}

impl OwnParser for MesonParser {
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
