use crate::infra::languages::{Lexer, OwnParser};
use crate::infra::parsers::Parsers;
use crate::models::{SpanKind, StarlarkToken, SyntaxRules};

#[derive(Debug)]
pub struct StarlarkParser {
    lexer: Lexer,
}

impl StarlarkParser {
    pub const TOKENS: &[StarlarkToken] = &[
        StarlarkToken::Comment,
        StarlarkToken::Identifier,
        StarlarkToken::Keyword,
        StarlarkToken::Quoted,
    ];

    const fn kind(token: StarlarkToken) -> Option<SpanKind> {
        match token {
            StarlarkToken::Comment => Some(SpanKind::Comment),
            StarlarkToken::Identifier => Some(SpanKind::Name),
            StarlarkToken::Quoted => Some(SpanKind::Quoted),
            StarlarkToken::Keyword => None,
        }
    }

    pub fn new() -> Option<Box<Self>> {
        Lexer::new(include_str!("../../../assets/parsers/starlark.toml"))
            .map(|lexer| Box::new(Self { lexer }))
    }
}

impl OwnParser for StarlarkParser {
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
