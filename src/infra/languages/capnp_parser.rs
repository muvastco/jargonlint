use crate::infra::languages::{Lexer, OwnParser};
use crate::infra::parsers::Parsers;
use crate::models::{CapnpToken, SpanKind, SyntaxRules};

#[derive(Debug)]
pub struct CapnpParser {
    lexer: Lexer,
}

impl CapnpParser {
    pub const TOKENS: &[CapnpToken] = &[
        CapnpToken::Comment,
        CapnpToken::Identifier,
        CapnpToken::Keyword,
        CapnpToken::Quoted,
    ];

    const fn kind(token: CapnpToken) -> Option<SpanKind> {
        match token {
            CapnpToken::Comment => Some(SpanKind::Comment),
            CapnpToken::Identifier => Some(SpanKind::Name),
            CapnpToken::Quoted => Some(SpanKind::Quoted),
            CapnpToken::Keyword => None,
        }
    }

    pub fn new() -> Option<Box<Self>> {
        Lexer::new(include_str!("../../../assets/parsers/capnp.toml"))
            .map(|lexer| Box::new(Self { lexer }))
    }
}

impl OwnParser for CapnpParser {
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
