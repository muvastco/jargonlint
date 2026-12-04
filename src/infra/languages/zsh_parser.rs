use crate::infra::languages::Lexer;
use crate::infra::parsers::Parsers;
use crate::models::{SpanKind, SyntaxRules, ZshToken};

#[derive(Debug)]
pub struct ZshParser {
    lexer: Lexer,
}

impl ZshParser {
    pub const TOKENS: &[ZshToken] = &[
        ZshToken::Comment,
        ZshToken::Identifier,
        ZshToken::Keyword,
        ZshToken::Quoted,
    ];

    const fn kind(token: ZshToken) -> Option<SpanKind> {
        match token {
            ZshToken::Comment => Some(SpanKind::Comment),
            ZshToken::Identifier => Some(SpanKind::Name),
            ZshToken::Quoted => Some(SpanKind::Quoted),
            ZshToken::Keyword => None,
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
        Lexer::new(include_str!("../../../assets/parsers/zsh.toml"))
            .map(|lexer| Box::new(Self { lexer }))
    }
}
