use crate::model::Str;

#[derive(Debug)]
pub struct TermPair {
    pub field: Str,
    pub lead: Str,
    pub uses: Vec<Str>,
}
