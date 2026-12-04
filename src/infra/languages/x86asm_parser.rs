use crate::infra::languages::{Lexer, OwnParser};
use crate::infra::parsers::Parsers;
use crate::models::{SpanKind, SyntaxRules, X86asmToken};

#[derive(Debug)]
pub struct X86asmParser {
    lexer: Lexer,
}

impl X86asmParser {
    pub const TOKENS: &[X86asmToken] = &[
        X86asmToken::Comment,
        X86asmToken::Identifier,
        X86asmToken::Keyword,
        X86asmToken::Quoted,
    ];

    const fn kind(token: X86asmToken) -> Option<SpanKind> {
        match token {
            X86asmToken::Comment => Some(SpanKind::Comment),
            X86asmToken::Identifier => Some(SpanKind::Name),
            X86asmToken::Quoted => Some(SpanKind::Quoted),
            X86asmToken::Keyword => None,
        }
    }

    pub fn new() -> Option<Box<Self>> {
        Lexer::new(include_str!("../../../assets/parsers/x86asm.toml"))
            .map(|lexer| Box::new(Self { lexer }))
    }
}

impl OwnParser for X86asmParser {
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
