use crate::infra::languages::{Lexer, OwnParser};
use crate::infra::parsers::Parsers;
use crate::models::{PythonToken, SpanKind, SyntaxRules};

#[derive(Debug)]
pub struct PythonParser {
    lexer: Lexer,
}

impl PythonParser {
    pub const TOKENS: &[PythonToken] = &[
        PythonToken::Comment,
        PythonToken::Identifier,
        PythonToken::Keyword,
        PythonToken::Quoted,
    ];

    const fn kind(token: PythonToken) -> Option<SpanKind> {
        match token {
            PythonToken::Comment => Some(SpanKind::Comment),
            PythonToken::Identifier => Some(SpanKind::Name),
            PythonToken::Quoted => Some(SpanKind::Quoted),
            PythonToken::Keyword => None,
        }
    }

    pub fn new() -> Option<Box<Self>> {
        Lexer::new(include_str!("../../../assets/parsers/python.toml"))
            .map(|lexer| Box::new(Self { lexer }))
    }
}

impl OwnParser for PythonParser {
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
