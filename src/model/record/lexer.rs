use crate::model::{Region, SpanKind};
use crate::shared::{Pattern, Set, Str};

#[derive(Debug)]
pub struct Lexer {
    pub braces: Option<(Str, Str)>,
    pub identifier: usize,
    pub keep: Vec<Pattern>,
    pub keyword: usize,
    pub keywords: Set<Str>,
    pub kinds: Vec<SpanKind>,
    pub member: Str,
    pub regions: Vec<Region>,
    pub require: Option<Pattern>,
    pub tokens: Vec<Str>,
    pub word: Pattern,
}
