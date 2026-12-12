use crate::model::FileConfig;

#[derive(Debug)]
pub struct Builtin {
    pub exit_failed: u8,
    pub files: FileConfig,
}
