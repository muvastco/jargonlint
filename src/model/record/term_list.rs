use crate::model::{Str, TermPair};

#[derive(Debug)]
pub struct TermList {
    pub consistent: Vec<(Str, usize)>,
    pub pairs: Vec<TermPair>,
}
