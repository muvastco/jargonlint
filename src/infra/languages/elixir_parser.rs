use crate::infra::languages::{Lexer, OwnParser};
use crate::infra::parsers::Parsers;
use crate::models::{ElixirToken, SpanKind, SyntaxRules};

#[derive(Debug)]
pub struct ElixirParser {
    lexer: Lexer,
}

impl ElixirParser {
    pub const TOKENS: &[ElixirToken] = &[
        ElixirToken::Comment,
        ElixirToken::Identifier,
        ElixirToken::Keyword,
        ElixirToken::Quoted,
    ];

    const fn kind(token: ElixirToken) -> Option<SpanKind> {
        match token {
            ElixirToken::Comment => Some(SpanKind::Comment),
            ElixirToken::Identifier => Some(SpanKind::Name),
            ElixirToken::Quoted => Some(SpanKind::Quoted),
            ElixirToken::Keyword => None,
        }
    }

    pub fn new() -> Option<Box<Self>> {
        Lexer::new(include_str!("../../../assets/parsers/elixir.toml"))
            .map(|lexer| Box::new(Self { lexer }))
    }
}

impl OwnParser for ElixirParser {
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
