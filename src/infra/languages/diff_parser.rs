use crate::infra::languages::{Lexer, OwnParser};
use crate::infra::parsers::Parsers;
use crate::models::{DiffToken, SpanKind, SyntaxRules};

#[derive(Debug)]
pub struct DiffParser {
    lexer: Lexer,
}

impl DiffParser {
    pub const TOKENS: &[DiffToken] = &[
        DiffToken::Fixed,
        DiffToken::Identifier,
        DiffToken::Keyword,
        DiffToken::Name,
        DiffToken::Quoted,
    ];

    const fn kind(token: DiffToken) -> Option<SpanKind> {
        match token {
            DiffToken::Identifier | DiffToken::Name => Some(SpanKind::Name),
            DiffToken::Quoted => Some(SpanKind::Quoted),
            DiffToken::Fixed | DiffToken::Keyword => None,
        }
    }

    pub fn new() -> Option<Box<Self>> {
        Lexer::new(include_str!("../../../assets/parsers/diff.toml"))
            .map(|lexer| Box::new(Self { lexer }))
    }
}

impl OwnParser for DiffParser {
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
