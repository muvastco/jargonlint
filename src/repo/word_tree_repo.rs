use crate::shared::{Dictionary, WordTree};

static TREE: WordTree = include!(concat!(env!("OUT_DIR"), "/wordnet.rs"));

#[derive(Debug)]
pub struct WordTreeRepo;

impl WordTreeRepo {
    pub fn tree() -> &'static WordTree {
        &TREE
    }
}
