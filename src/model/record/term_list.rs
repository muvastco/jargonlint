use crate::model::TermPair;
use crate::shared::Str;

#[derive(Debug)]
pub struct TermList {
    pub consistent: Vec<(Str, usize)>,
    pub pairs: Vec<TermPair>,
}
