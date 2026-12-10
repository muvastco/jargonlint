use crate::model::{FilePath, Hit};

#[derive(Debug, PartialEq, Eq)]
pub struct FileHitSet<'lint> {
    pub path: FilePath,
    pub hits: Vec<Hit<'lint>>,
}

impl<'lint> FileHitSet<'lint> {
    pub fn new(path: FilePath, mut hits: Vec<Hit<'lint>>) -> Self {
        hits.sort();
        Self { path, hits }
    }
}
