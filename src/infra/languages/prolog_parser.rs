use crate::infra::languages::{Lexer, OwnParser};
use crate::infra::parsers::Parsers;
use crate::models::{PrologToken, SpanKind, SyntaxRules};

#[derive(Debug)]
pub struct PrologParser {
    lexer: Lexer,
}

impl PrologParser {
    pub const TOKENS: &[PrologToken] = &[
        PrologToken::Comment,
        PrologToken::Identifier,
        PrologToken::Keyword,
        PrologToken::Quoted,
    ];

    const fn kind(token: PrologToken) -> Option<SpanKind> {
        match token {
            PrologToken::Comment => Some(SpanKind::Comment),
            PrologToken::Identifier => Some(SpanKind::Name),
            PrologToken::Quoted => Some(SpanKind::Quoted),
            PrologToken::Keyword => None,
        }
    }

    pub fn new() -> Option<Box<Self>> {
        Lexer::new(include_str!("../../../assets/parsers/prolog.toml"))
            .map(|lexer| Box::new(Self { lexer }))
    }
}

impl OwnParser for PrologParser {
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
