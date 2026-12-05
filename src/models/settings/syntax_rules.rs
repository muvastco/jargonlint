use std::collections::HashMap;

use crate::models::{Pattern, Str};

#[derive(Debug)]
pub struct SyntaxRules {
    pub depth: usize,
    pub files: HashMap<Str, Str>,
    pub member: Str,
    pub nesting: usize,
    pub newline: Str,
    pub parsers: HashMap<Str, Str>,
    pub shebang: Str,
    pub word: Pattern,
}
