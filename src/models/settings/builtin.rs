use crate::models::FileRules;

#[derive(Debug)]
pub struct Builtin {
    pub exit_failed: u8,
    pub files: FileRules,
}
