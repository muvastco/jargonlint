use crate::infra::languages::{Lexer, OwnParser};
use crate::infra::parsers::Parsers;
use crate::models::{MakeToken, SpanKind, SyntaxRules};

#[derive(Debug)]
pub struct MakeParser {
    lexer: Lexer,
}

impl MakeParser {
    pub const TOKENS: &[MakeToken] = &[
        MakeToken::Args,
        MakeToken::Comment,
        MakeToken::Identifier,
        MakeToken::Keyword,
        MakeToken::Name,
        MakeToken::Quoted,
    ];

    const fn kind(token: MakeToken) -> Option<SpanKind> {
        match token {
            MakeToken::Comment => Some(SpanKind::Comment),
            MakeToken::Identifier | MakeToken::Name => Some(SpanKind::Name),
            MakeToken::Quoted => Some(SpanKind::Quoted),
            MakeToken::Args | MakeToken::Keyword => None,
        }
    }

    pub fn new() -> Option<Box<Self>> {
        Lexer::new(include_str!("../../../assets/parsers/make.toml"))
            .map(|lexer| Box::new(Self { lexer }))
    }
}

impl OwnParser for MakeParser {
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
