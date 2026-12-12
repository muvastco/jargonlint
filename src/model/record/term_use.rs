use crate::shared::Str;

#[derive(Debug)]
pub struct TermUse {
    pub field: Str,
    pub file: usize,
    pub lead: Str,
    pub line: usize,
    pub owner: Str,
}
