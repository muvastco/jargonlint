use std::collections::HashMap;

use crate::model::{Sniff, Str};

#[derive(Debug)]
pub struct SyntaxRuleSet {
    pub default: Str,
    pub depth: usize,
    pub files: HashMap<Str, Str>,
    pub nesting: usize,
    pub newline: Str,
    pub parser: Option<Str>,
    pub parsers: HashMap<Str, Str>,
    pub shebang: Str,
    pub sniff: HashMap<Str, Vec<Sniff>>,
}
