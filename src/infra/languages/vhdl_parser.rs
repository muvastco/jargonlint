use crate::infra::languages::{Lexer, OwnParser};
use crate::infra::parsers::Parsers;
use crate::models::{SpanKind, SyntaxRules, VhdlToken};

#[derive(Debug)]
pub struct VhdlParser {
    lexer: Lexer,
}

impl VhdlParser {
    pub const TOKENS: &[VhdlToken] = &[
        VhdlToken::Comment,
        VhdlToken::Identifier,
        VhdlToken::Keyword,
        VhdlToken::Quoted,
    ];

    const fn kind(token: VhdlToken) -> Option<SpanKind> {
        match token {
            VhdlToken::Comment => Some(SpanKind::Comment),
            VhdlToken::Identifier => Some(SpanKind::Name),
            VhdlToken::Quoted => Some(SpanKind::Quoted),
            VhdlToken::Keyword => None,
        }
    }

    pub fn new() -> Option<Box<Self>> {
        Lexer::new(include_str!("../../../assets/parsers/vhdl.toml"))
            .map(|lexer| Box::new(Self { lexer }))
    }
}

impl OwnParser for VhdlParser {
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
