use crate::shared::Str;

#[derive(Debug)]
pub struct BranchConfig {
    pub cases: Vec<Str>,
    pub current: Vec<Str>,
    pub prefixes: Vec<Str>,
    pub separator: Str,
    pub skip: Vec<Str>,
}
