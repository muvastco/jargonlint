use crate::models::{FilePath, Hit};

#[derive(Debug, PartialEq, Eq)]
pub struct FileHits<'lint> {
    pub path: FilePath,
    pub hits: Vec<Hit<'lint>>,
}

impl<'lint> FileHits<'lint> {
    pub fn new(path: FilePath, mut hits: Vec<Hit<'lint>>) -> Self {
        hits.sort();
        Self { path, hits }
    }
}
