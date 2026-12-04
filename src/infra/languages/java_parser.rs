use crate::infra::languages::{Lexer, OwnParser};
use crate::infra::parsers::Parsers;
use crate::models::{JavaToken, SpanKind, SyntaxRules};

#[derive(Debug)]
pub struct JavaParser {
    lexer: Lexer,
}

impl JavaParser {
    pub const TOKENS: &[JavaToken] = &[
        JavaToken::Comment,
        JavaToken::Identifier,
        JavaToken::Keyword,
        JavaToken::Quoted,
    ];

    const fn kind(token: JavaToken) -> Option<SpanKind> {
        match token {
            JavaToken::Comment => Some(SpanKind::Comment),
            JavaToken::Identifier => Some(SpanKind::Name),
            JavaToken::Quoted => Some(SpanKind::Quoted),
            JavaToken::Keyword => None,
        }
    }

    pub fn new() -> Option<Box<Self>> {
        Lexer::new(include_str!("../../../assets/parsers/java.toml"))
            .map(|lexer| Box::new(Self { lexer }))
    }
}

impl OwnParser for JavaParser {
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
