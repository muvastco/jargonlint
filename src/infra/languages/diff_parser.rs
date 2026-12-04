use crate::infra::languages::Lexer;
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

    pub const fn lexer(&self) -> &Lexer {
        &self.lexer
    }

    pub fn marks(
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

    pub fn new() -> Option<Box<Self>> {
        Lexer::new(include_str!("../../../assets/parsers/diff.toml"))
            .map(|lexer| Box::new(Self { lexer }))
    }
}
