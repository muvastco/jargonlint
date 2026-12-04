use crate::infra::languages::{Lexer, OwnParser};
use crate::infra::parsers::Parsers;
use crate::models::{SpanKind, SyntaxRules, VimToken};

#[derive(Debug)]
pub struct VimParser {
    lexer: Lexer,
}

impl VimParser {
    pub const TOKENS: &[VimToken] = &[
        VimToken::Comment,
        VimToken::Identifier,
        VimToken::Keyword,
        VimToken::Name,
        VimToken::Quoted,
    ];

    const fn kind(token: VimToken) -> Option<SpanKind> {
        match token {
            VimToken::Comment => Some(SpanKind::Comment),
            VimToken::Identifier | VimToken::Name => Some(SpanKind::Name),
            VimToken::Quoted => Some(SpanKind::Quoted),
            VimToken::Keyword => None,
        }
    }

    pub fn new() -> Option<Box<Self>> {
        Lexer::new(include_str!("../../../assets/parsers/vim.toml"))
            .map(|lexer| Box::new(Self { lexer }))
    }
}

impl OwnParser for VimParser {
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
