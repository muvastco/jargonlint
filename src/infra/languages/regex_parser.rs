use crate::infra::languages::{Lexer, OwnParser};
use crate::infra::parsers::Parsers;
use crate::models::{RegexToken, SpanKind, SyntaxRules};

#[derive(Debug)]
pub struct RegexParser {
    lexer: Lexer,
}

impl RegexParser {
    pub const TOKENS: &[RegexToken] = &[
        RegexToken::Identifier,
        RegexToken::Keyword,
        RegexToken::Name,
    ];

    const fn kind(token: RegexToken) -> Option<SpanKind> {
        match token {
            RegexToken::Identifier => Some(SpanKind::Quoted),
            RegexToken::Name => Some(SpanKind::Name),
            RegexToken::Keyword => None,
        }
    }

    pub fn new() -> Option<Box<Self>> {
        Lexer::new(include_str!("../../../assets/parsers/regex.toml"))
            .map(|lexer| Box::new(Self { lexer }))
    }
}

impl OwnParser for RegexParser {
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
