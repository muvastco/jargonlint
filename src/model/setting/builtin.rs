use crate::model::{FileConfig, GitConfig};

#[derive(Debug)]
pub struct Builtin {
    pub exit_failed: u8,
    pub files: FileConfig,
    pub git: GitConfig,
}
