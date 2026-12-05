use crate::models::{Pattern, Region, Set, SpanKind, Str};

#[derive(Debug)]
pub struct Lexer {
    pub braces: Option<(Str, Str)>,
    pub identifier: usize,
    pub keyword: usize,
    pub keywords: Set<Str>,
    pub kinds: Vec<SpanKind>,
    pub member: Str,
    pub regions: Vec<Region>,
    pub require: Option<Pattern>,
    pub tokens: Vec<Str>,
    pub word: Pattern,
}
