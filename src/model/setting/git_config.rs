use crate::model::{BranchConfig, CommitConfig};

#[derive(Debug)]
pub struct GitConfig {
    pub branch: BranchConfig,
    pub commit: CommitConfig,
}
