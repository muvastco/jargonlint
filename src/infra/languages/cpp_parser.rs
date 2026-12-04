use crate::infra::languages::{Lexer, OwnParser};
use crate::infra::parsers::Parsers;
use crate::models::{CppToken, SpanKind, SyntaxRules};

#[derive(Debug)]
pub struct CppParser {
    lexer: Lexer,
}

impl CppParser {
    pub const TOKENS: &[CppToken] = &[
        CppToken::Comment,
        CppToken::Identifier,
        CppToken::Keyword,
        CppToken::Quoted,
    ];

    const fn kind(token: CppToken) -> Option<SpanKind> {
        match token {
            CppToken::Comment => Some(SpanKind::Comment),
            CppToken::Identifier => Some(SpanKind::Name),
            CppToken::Quoted => Some(SpanKind::Quoted),
            CppToken::Keyword => None,
        }
    }

    pub fn new() -> Option<Box<Self>> {
        Lexer::new(include_str!("../../../assets/parsers/cpp.toml"))
            .map(|lexer| Box::new(Self { lexer }))
    }
}

impl OwnParser for CppParser {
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
