use crate::model::{SwapKeep, SwapTarget, WordClass};

#[derive(Debug, Eq, PartialEq)]
pub struct Swap<'words> {
    pub class: Option<WordClass>,
    pub keep: Option<SwapKeep>,
    pub targets: Vec<SwapTarget<'words>>,
    pub uses: usize,
    pub word: &'words str,
}
