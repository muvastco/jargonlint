use crate::model::Problem;

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Hit<'lint> {
    pub line: usize,
    pub col: usize,
    pub problem: Problem<'lint>,
}
