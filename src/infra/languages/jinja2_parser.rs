use crate::infra::languages::{Lexer, OwnParser};
use crate::infra::parsers::Parsers;
use crate::models::{Jinja2Token, SpanKind, SyntaxRules};

#[derive(Debug)]
pub struct Jinja2Parser {
    lexer: Lexer,
}

impl Jinja2Parser {
    pub const TOKENS: &[Jinja2Token] = &[
        Jinja2Token::Comment,
        Jinja2Token::Identifier,
        Jinja2Token::Keyword,
        Jinja2Token::Quoted,
        Jinja2Token::Text,
    ];

    const fn kind(token: Jinja2Token) -> Option<SpanKind> {
        match token {
            Jinja2Token::Comment => Some(SpanKind::Comment),
            Jinja2Token::Identifier => Some(SpanKind::Name),
            Jinja2Token::Quoted => Some(SpanKind::Quoted),
            Jinja2Token::Text => Some(SpanKind::Text),
            Jinja2Token::Keyword => None,
        }
    }

    pub fn new() -> Option<Box<Self>> {
        Lexer::new(include_str!("../../../assets/parsers/jinja2.toml"))
            .map(|lexer| Box::new(Self { lexer }))
    }
}

impl OwnParser for Jinja2Parser {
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
