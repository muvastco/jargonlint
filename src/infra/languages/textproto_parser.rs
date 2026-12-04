use crate::infra::languages::{Lexer, OwnParser};
use crate::infra::parsers::Parsers;
use crate::models::{SpanKind, SyntaxRules, TextprotoToken};

#[derive(Debug)]
pub struct TextprotoParser {
    lexer: Lexer,
}

impl TextprotoParser {
    pub const TOKENS: &[TextprotoToken] = &[
        TextprotoToken::Comment,
        TextprotoToken::Field,
        TextprotoToken::Identifier,
        TextprotoToken::Keyword,
        TextprotoToken::Quoted,
    ];

    const fn kind(token: TextprotoToken) -> Option<SpanKind> {
        match token {
            TextprotoToken::Comment => Some(SpanKind::Comment),
            TextprotoToken::Field => Some(SpanKind::Name),
            TextprotoToken::Quoted => Some(SpanKind::Quoted),
            TextprotoToken::Identifier | TextprotoToken::Keyword => None,
        }
    }

    pub fn new() -> Option<Box<Self>> {
        Lexer::new(include_str!("../../../assets/parsers/textproto.toml"))
            .map(|lexer| Box::new(Self { lexer }))
    }
}

impl OwnParser for TextprotoParser {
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
