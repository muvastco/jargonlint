use crate::infra::languages::{Lexer, OwnParser};
use crate::infra::parsers::Parsers;
use crate::models::{ClojureToken, SpanKind, SyntaxRules};

#[derive(Debug)]
pub struct ClojureParser {
    lexer: Lexer,
}

impl ClojureParser {
    pub const TOKENS: &[ClojureToken] = &[
        ClojureToken::Comment,
        ClojureToken::Identifier,
        ClojureToken::Keyword,
        ClojureToken::Quoted,
    ];

    const fn kind(token: ClojureToken) -> Option<SpanKind> {
        match token {
            ClojureToken::Comment => Some(SpanKind::Comment),
            ClojureToken::Identifier => Some(SpanKind::Name),
            ClojureToken::Quoted => Some(SpanKind::Quoted),
            ClojureToken::Keyword => None,
        }
    }

    pub fn new() -> Option<Box<Self>> {
        Lexer::new(include_str!("../../../assets/parsers/clojure.toml"))
            .map(|lexer| Box::new(Self { lexer }))
    }
}

impl OwnParser for ClojureParser {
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
