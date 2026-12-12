use crate::model::{Sniff, SpanKind};
use crate::shared::{Map, Str};

#[derive(Debug)]
pub struct Syntax {
    pub check: Vec<SpanKind>,
    pub gap_kinds: Vec<SpanKind>,
    pub grade: Vec<SpanKind>,
    pub join: Vec<SpanKind>,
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
