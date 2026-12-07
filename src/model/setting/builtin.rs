use crate::model::FileRuleSet;

#[derive(Debug)]
pub struct Builtin {
    pub exit_failed: u8,
    pub files: FileRuleSet,
}
