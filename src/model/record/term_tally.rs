use crate::model::TermUse;
use crate::shared::Str;

#[derive(Debug, Default)]
pub struct TermTally {
    pub breaks: Vec<TermUse>,
    pub docs: Vec<TermUse>,
    pub fits: Vec<Str>,
}
