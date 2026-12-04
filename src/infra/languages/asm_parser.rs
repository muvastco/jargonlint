use crate::infra::languages::{Lexer, OwnParser};
use crate::infra::parsers::Parsers;
use crate::models::{AsmToken, SpanKind, SyntaxRules};

#[derive(Debug)]
pub struct AsmParser {
    lexer: Lexer,
}

impl AsmParser {
    pub const TOKENS: &[AsmToken] = &[
        AsmToken::Comment,
        AsmToken::Identifier,
        AsmToken::Keyword,
        AsmToken::Quoted,
    ];

    const fn kind(token: AsmToken) -> Option<SpanKind> {
        match token {
            AsmToken::Comment => Some(SpanKind::Comment),
            AsmToken::Identifier => Some(SpanKind::Name),
            AsmToken::Quoted => Some(SpanKind::Quoted),
            AsmToken::Keyword => None,
        }
    }

    pub fn new() -> Option<Box<Self>> {
        Lexer::new(include_str!("../../../assets/parsers/asm.toml"))
            .map(|lexer| Box::new(Self { lexer }))
    }
}

impl OwnParser for AsmParser {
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
