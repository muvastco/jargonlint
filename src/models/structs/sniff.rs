use crate::models::{Pattern, Str};

#[derive(Debug)]
pub struct Sniff {
    pub find: Pattern,
    pub parser: Str,
    pub unless: Option<Pattern>,
}
