use crate::infra::languages::{Lexer, OwnParser};
use crate::infra::parsers::Parsers;
use crate::models::{NixToken, SpanKind, SyntaxRules};

#[derive(Debug)]
pub struct NixParser {
    lexer: Lexer,
}

impl NixParser {
    pub const TOKENS: &[NixToken] = &[
        NixToken::Comment,
        NixToken::Identifier,
        NixToken::Keyword,
        NixToken::Quoted,
    ];

    const fn kind(token: NixToken) -> Option<SpanKind> {
        match token {
            NixToken::Comment => Some(SpanKind::Comment),
            NixToken::Identifier => Some(SpanKind::Name),
            NixToken::Quoted => Some(SpanKind::Quoted),
            NixToken::Keyword => None,
        }
    }

    pub fn new() -> Option<Box<Self>> {
        Lexer::new(include_str!("../../../assets/parsers/nix.toml"))
            .map(|lexer| Box::new(Self { lexer }))
    }
}

impl OwnParser for NixParser {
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
