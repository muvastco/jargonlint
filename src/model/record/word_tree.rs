use crate::shared::Dictionary;

#[derive(Debug)]
pub struct WordTree {
    pub entries: &'static str,
    pub entry_ends: &'static [u32],
    pub name: &'static str,
    pub none: &'static str,
    pub set_ends: &'static [u32],
    pub sets: &'static str,
    pub words: Dictionary,
}
