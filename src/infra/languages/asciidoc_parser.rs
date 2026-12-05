use crate::infra::languages::{Lexer, OwnParser};
use crate::infra::parsers::Parsers;
use crate::models::{AsciidocToken, SpanKind, SyntaxRules};

#[derive(Debug)]
pub struct AsciidocParser {
    lexer: Lexer,
}

impl AsciidocParser {
    pub const TOKENS: &[AsciidocToken] = &[
        AsciidocToken::Comment,
        AsciidocToken::Identifier,
        AsciidocToken::Keyword,
        AsciidocToken::Quoted,
        AsciidocToken::Text,
    ];

    const fn kind(token: AsciidocToken) -> Option<SpanKind> {
        match token {
            AsciidocToken::Comment => Some(SpanKind::Comment),
            AsciidocToken::Identifier => Some(SpanKind::Name),
            AsciidocToken::Quoted => Some(SpanKind::Quoted),
            AsciidocToken::Text => Some(SpanKind::Text),
            AsciidocToken::Keyword => None,
        }
    }

    pub fn new() -> Option<Box<Self>> {
        Lexer::new(include_str!("../../../assets/parsers/asciidoc.toml"))
            .map(|lexer| Box::new(Self { lexer }))
    }
}

impl OwnParser for AsciidocParser {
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
