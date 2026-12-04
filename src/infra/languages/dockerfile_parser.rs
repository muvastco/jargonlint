use crate::infra::languages::{Lexer, OwnParser};
use crate::infra::parsers::Parsers;
use crate::models::{DockerfileToken, SpanKind, SyntaxRules};

#[derive(Debug)]
pub struct DockerfileParser {
    lexer: Lexer,
}

impl DockerfileParser {
    pub const TOKENS: &[DockerfileToken] = &[
        DockerfileToken::Comment,
        DockerfileToken::Identifier,
        DockerfileToken::Keyword,
        DockerfileToken::Quoted,
    ];

    const fn kind(token: DockerfileToken) -> Option<SpanKind> {
        match token {
            DockerfileToken::Comment => Some(SpanKind::Comment),
            DockerfileToken::Identifier => Some(SpanKind::Name),
            DockerfileToken::Quoted => Some(SpanKind::Quoted),
            DockerfileToken::Keyword => None,
        }
    }

    pub fn new() -> Option<Box<Self>> {
        Lexer::new(include_str!("../../../assets/parsers/dockerfile.toml"))
            .map(|lexer| Box::new(Self { lexer }))
    }
}

impl OwnParser for DockerfileParser {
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
