use crate::infra::languages::{Lexer, OwnParser};
use crate::infra::parsers::Parsers;
use crate::models::{ErlangToken, SpanKind, SyntaxRules};

#[derive(Debug)]
pub struct ErlangParser {
    lexer: Lexer,
}

impl ErlangParser {
    pub const TOKENS: &[ErlangToken] = &[
        ErlangToken::Comment,
        ErlangToken::Identifier,
        ErlangToken::Keyword,
        ErlangToken::Quoted,
    ];

    const fn kind(token: ErlangToken) -> Option<SpanKind> {
        match token {
            ErlangToken::Comment => Some(SpanKind::Comment),
            ErlangToken::Identifier => Some(SpanKind::Name),
            ErlangToken::Quoted => Some(SpanKind::Quoted),
            ErlangToken::Keyword => None,
        }
    }

    pub fn new() -> Option<Box<Self>> {
        Lexer::new(include_str!("../../../assets/parsers/erlang.toml"))
            .map(|lexer| Box::new(Self { lexer }))
    }
}

impl OwnParser for ErlangParser {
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
