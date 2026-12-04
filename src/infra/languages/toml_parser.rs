use crate::infra::languages::Lexer;
use crate::infra::parsers::Parsers;
use crate::models::{SpanKind, SyntaxRules, TomlToken};

#[derive(Debug)]
pub struct TomlParser {
    lexer: Lexer,
}

impl TomlParser {
    pub const TOKENS: &[TomlToken] = &[
        TomlToken::Comment,
        TomlToken::Identifier,
        TomlToken::Keyword,
        TomlToken::Number,
        TomlToken::Quoted,
    ];

    const fn kind(token: TomlToken) -> Option<SpanKind> {
        match token {
            TomlToken::Comment => Some(SpanKind::Comment),
            TomlToken::Identifier => Some(SpanKind::Name),
            TomlToken::Quoted => Some(SpanKind::Quoted),
            TomlToken::Keyword | TomlToken::Number => None,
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
            });
        Some(())
    }

    pub fn new() -> Option<Box<Self>> {
        Lexer::new(include_str!("../../../assets/parsers/toml.toml"))
            .map(|lexer| Box::new(Self { lexer }))
    }
}
