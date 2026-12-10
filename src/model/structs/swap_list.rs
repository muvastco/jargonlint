use crate::model::{Merge, Swap};

#[derive(Debug)]
pub struct SwapList<'words> {
    pub best_case: usize,
    pub merges: Vec<Merge<'words>>,
    pub swaps: Vec<Swap<'words>>,
    pub words: usize,
}
