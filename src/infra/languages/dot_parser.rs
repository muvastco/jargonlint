use crate::infra::languages::{Lexer, OwnParser};
use crate::infra::parsers::Parsers;
use crate::models::{DotToken, SpanKind, SyntaxRules};

#[derive(Debug)]
pub struct DotParser {
    lexer: Lexer,
}

impl DotParser {
    pub const TOKENS: &[DotToken] = &[
        DotToken::Comment,
        DotToken::Html,
        DotToken::Identifier,
        DotToken::Keyword,
        DotToken::Quoted,
    ];

    const fn kind(token: DotToken) -> Option<SpanKind> {
        match token {
            DotToken::Comment => Some(SpanKind::Comment),
            DotToken::Html | DotToken::Identifier => Some(SpanKind::Name),
            DotToken::Quoted => Some(SpanKind::Quoted),
            DotToken::Keyword => None,
        }
    }

    pub fn new() -> Option<Box<Self>> {
        Lexer::new(include_str!("../../../assets/parsers/dot.toml"))
            .map(|lexer| Box::new(Self { lexer }))
    }
}

impl OwnParser for DotParser {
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
