use crate::shared::Str;

#[derive(Debug, PartialEq, Eq)]
pub struct Sentence {
    pub col: usize,
    pub line: usize,
    pub text: Str,
}
