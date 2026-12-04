use crate::infra::deserialization::Deserialization;
use crate::infra::languages::{Lexeme, Scan};
use crate::models::{Pattern, Region, Set, Str, SyntaxRules};

#[derive(Debug)]
pub struct Lexer {
    pub braces: Option<(Str, Str)>,
    pub identifier: usize,
    pub keyword: usize,
    pub keywords: Set<Str>,
    pub member: Option<Str>,
    pub regions: Vec<Region>,
    pub word: Option<Pattern>,
}

impl Lexer {
    pub fn lex<'run>(&'run self, text: &'run str, rules: &'run SyntaxRules) -> Vec<Lexeme<'run>> {
        Scan::new(self, text, rules).run()
    }

    pub fn new(source: &str) -> Option<Self> {
        Deserialization::lexer(source)
    }
}
