use crate::infra::languages::{Lexer, OwnParser};
use crate::infra::parsers::Parsers;
use crate::models::{ElispToken, SpanKind, SyntaxRules};

#[derive(Debug)]
pub struct ElispParser {
    lexer: Lexer,
}

impl ElispParser {
    pub const TOKENS: &[ElispToken] = &[
        ElispToken::Comment,
        ElispToken::Identifier,
        ElispToken::Keyword,
        ElispToken::Quoted,
    ];

    const fn kind(token: ElispToken) -> Option<SpanKind> {
        match token {
            ElispToken::Comment => Some(SpanKind::Comment),
            ElispToken::Identifier => Some(SpanKind::Name),
            ElispToken::Quoted => Some(SpanKind::Quoted),
            ElispToken::Keyword => None,
        }
    }

    pub fn new() -> Option<Box<Self>> {
        Lexer::new(include_str!("../../../assets/parsers/elisp.toml"))
            .map(|lexer| Box::new(Self { lexer }))
    }
}

impl OwnParser for ElispParser {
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
