use crate::infra::languages::{Lexer, OwnParser};
use crate::infra::parsers::Parsers;
use crate::models::{SpanKind, SvelteToken, SyntaxRules};

#[derive(Debug)]
pub struct SvelteParser {
    lexer: Lexer,
}

impl SvelteParser {
    pub const TOKENS: &[SvelteToken] = &[
        SvelteToken::Comment,
        SvelteToken::Identifier,
        SvelteToken::Keyword,
        SvelteToken::Quoted,
    ];

    const fn kind(token: SvelteToken) -> Option<SpanKind> {
        match token {
            SvelteToken::Comment => Some(SpanKind::Comment),
            SvelteToken::Identifier => Some(SpanKind::Name),
            SvelteToken::Quoted => Some(SpanKind::Quoted),
            SvelteToken::Keyword => None,
        }
    }

    pub fn new() -> Option<Box<Self>> {
        Lexer::new(include_str!("../../../assets/parsers/svelte.toml"))
            .map(|lexer| Box::new(Self { lexer }))
    }
}

impl OwnParser for SvelteParser {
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
