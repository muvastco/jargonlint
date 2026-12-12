use crate::model::Hit;
use crate::shared::FilePath;

#[derive(Debug, PartialEq, Eq)]
pub struct FileHitSet<'lint> {
    pub path: FilePath,
    pub hits: Vec<Hit<'lint>>,
    pub heads: Vec<Hit<'lint>>,
}

impl<'lint> FileHitSet<'lint> {
    pub fn new(path: FilePath, mut hits: Vec<Hit<'lint>>) -> Self {
        hits.sort();
        Self {
            path,
            hits,
            heads: Vec::with_capacity(usize::MIN),
        }
    }
}
