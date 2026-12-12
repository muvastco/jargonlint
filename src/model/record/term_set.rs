use crate::shared::{Map, Set, Str, WordTree};

#[derive(Debug)]
pub struct TermSet {
    pub synonyms: Map<Str, Str>,
    pub tree: &'static WordTree,
    pub words: Set<Str>,
}
