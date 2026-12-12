use crate::model::Sniff;
use crate::shared::{Map, Str};

#[derive(Debug)]
pub struct SyntaxRuleSet {
    pub default: Str,
    pub depth: usize,
    pub files: Map<Str, Str>,
    pub nesting: usize,
    pub newline: Str,
    pub parser: Option<Str>,
    pub parsers: Map<Str, Str>,
    pub shebang: Str,
    pub sniff: Map<Str, Vec<Sniff>>,
}
