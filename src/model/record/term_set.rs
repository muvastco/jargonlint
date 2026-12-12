use crate::model::WordTree;
use crate::shared::{Map, Set, Str};

#[derive(Debug)]
pub struct TermSet {
    pub synonyms: Map<Str, Str>,
    pub tree: &'static WordTree,
    pub words: Set<Str>,
}
