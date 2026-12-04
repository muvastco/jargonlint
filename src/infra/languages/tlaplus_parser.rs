use crate::infra::languages::{Lexer, OwnParser};
use crate::infra::parsers::Parsers;
use crate::models::{SpanKind, SyntaxRules, TlaplusToken};

#[derive(Debug)]
pub struct TlaplusParser {
    lexer: Lexer,
}

impl TlaplusParser {
    pub const TOKENS: &[TlaplusToken] = &[
        TlaplusToken::Comment,
        TlaplusToken::Identifier,
        TlaplusToken::Keyword,
        TlaplusToken::Quoted,
    ];

    const fn kind(token: TlaplusToken) -> Option<SpanKind> {
        match token {
            TlaplusToken::Comment => Some(SpanKind::Comment),
            TlaplusToken::Identifier => Some(SpanKind::Name),
            TlaplusToken::Quoted => Some(SpanKind::Quoted),
            TlaplusToken::Keyword => None,
        }
    }

    pub fn new() -> Option<Box<Self>> {
        Lexer::new(include_str!("../../../assets/parsers/tlaplus.toml"))
            .map(|lexer| Box::new(Self { lexer }))
    }
}

impl OwnParser for TlaplusParser {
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
