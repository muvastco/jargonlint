use std::collections::HashMap;

use crate::models::{Pattern, Str};

#[derive(Debug)]
pub struct SyntaxRules {
    pub default: Str,
    pub depth: usize,
    pub files: HashMap<Str, Str>,
    pub nesting: usize,
    pub newline: Str,
    pub parser: Option<Str>,
    pub parsers: HashMap<Str, Str>,
    pub shebang: Str,
    pub sniff: HashMap<Str, Vec<(Pattern, Str)>>,
}
