use crate::infra::languages::{Lexer, OwnParser};
use crate::infra::parsers::Parsers;
use crate::models::{KdlToken, SpanKind, SyntaxRules};

#[derive(Debug)]
pub struct KdlParser {
    lexer: Lexer,
}

impl KdlParser {
    pub const TOKENS: &[KdlToken] = &[
        KdlToken::Comment,
        KdlToken::Identifier,
        KdlToken::Keyword,
        KdlToken::Number,
        KdlToken::Quoted,
    ];

    const fn kind(token: KdlToken) -> Option<SpanKind> {
        match token {
            KdlToken::Comment => Some(SpanKind::Comment),
            KdlToken::Identifier => Some(SpanKind::Name),
            KdlToken::Quoted => Some(SpanKind::Quoted),
            KdlToken::Keyword | KdlToken::Number => None,
        }
    }

    pub fn new() -> Option<Box<Self>> {
        Lexer::new(include_str!("../../../assets/parsers/kdl.toml"))
            .map(|lexer| Box::new(Self { lexer }))
    }
}

impl OwnParser for KdlParser {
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
