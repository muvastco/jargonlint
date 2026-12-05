use crate::infra::languages::{Lexer, OwnParser};
use crate::infra::parsers::Parsers;
use crate::models::{SpanKind, SyntaxRules};

#[derive(Debug)]
pub struct Jinja2Parser {
    lexer: Lexer,
}

impl Jinja2Parser {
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
        self.lexer.marks(parsers, text, rules, marks, depth)
    }

    fn tokens(&self) -> usize {
        self.lexer.tokens.len()
    }
}
