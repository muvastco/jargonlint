use crate::infra::languages::{Lexer, OwnParser};
use crate::infra::parsers::Parsers;
use crate::models::{SpanKind, SyntaxRules, WitToken};

#[derive(Debug)]
pub struct WitParser {
    lexer: Lexer,
}

impl WitParser {
    pub const TOKENS: &[WitToken] = &[
        WitToken::Comment,
        WitToken::Identifier,
        WitToken::Keyword,
        WitToken::Quoted,
    ];

    const fn kind(token: WitToken) -> Option<SpanKind> {
        match token {
            WitToken::Comment => Some(SpanKind::Comment),
            WitToken::Identifier => Some(SpanKind::Name),
            WitToken::Keyword => None,
            WitToken::Quoted => Some(SpanKind::Quoted),
        }
    }

    pub fn new() -> Option<Box<Self>> {
        Lexer::new(include_str!("../../../assets/parsers/wit.toml"))
            .map(|lexer| Box::new(Self { lexer }))
    }
}

impl OwnParser for WitParser {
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
