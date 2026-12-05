use std::collections::HashMap;

use crate::models::{Pattern, Str};

#[derive(Debug)]
pub struct SyntaxRules {
    pub depth: usize,
    pub files: HashMap<Str, Str>,
    pub member: Str,
    pub newline: Str,
    pub parsers: Vec<Str>,
    pub shebang: Str,
    pub word: Pattern,
}
