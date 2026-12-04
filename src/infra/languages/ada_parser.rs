use crate::infra::languages::{Lexer, OwnParser};
use crate::infra::parsers::Parsers;
use crate::models::{AdaToken, SpanKind, SyntaxRules};

#[derive(Debug)]
pub struct AdaParser {
    lexer: Lexer,
}

impl AdaParser {
    pub const TOKENS: &[AdaToken] = &[
        AdaToken::Comment,
        AdaToken::Identifier,
        AdaToken::Keyword,
        AdaToken::Quoted,
    ];

    const fn kind(token: AdaToken) -> Option<SpanKind> {
        match token {
            AdaToken::Comment => Some(SpanKind::Comment),
            AdaToken::Identifier => Some(SpanKind::Name),
            AdaToken::Quoted => Some(SpanKind::Quoted),
            AdaToken::Keyword => None,
        }
    }

    pub fn new() -> Option<Box<Self>> {
        Lexer::new(include_str!("../../../assets/parsers/ada.toml"))
            .map(|lexer| Box::new(Self { lexer }))
    }
}

impl OwnParser for AdaParser {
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
