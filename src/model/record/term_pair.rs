use crate::shared::Str;

#[derive(Debug)]
pub struct TermPair {
    pub field: Str,
    pub lead: Str,
    pub uses: Vec<(usize, usize)>,
}
