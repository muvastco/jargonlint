use crate::model::{Str, TermUse};

#[derive(Debug, Default)]
pub struct TermTally {
    pub breaks: Vec<TermUse>,
    pub docs: Vec<TermUse>,
    pub fits: Vec<Str>,
}
