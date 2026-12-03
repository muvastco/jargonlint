use std::collections::HashMap;

use crate::models::{SpanKind, Str};

#[derive(Debug)]
pub struct SyntaxRules {
    pub captures: HashMap<Str, SpanKind>,
    pub depth: usize,
    pub files: HashMap<Str, Str>,
    pub ignore: Vec<Str>,
    pub shebang: Str,
    pub split: char,
}
