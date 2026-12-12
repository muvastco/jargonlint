use crate::shared::{SniffPattern, Str};

#[derive(Debug)]
pub struct Sniff {
    pub find: SniffPattern,
    pub parser: Str,
    pub unless: Option<SniffPattern>,
}
