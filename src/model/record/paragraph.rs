use crate::shared::Str;

#[derive(Debug, PartialEq, Eq)]
pub struct Paragraph {
    pub from: Vec<usize>,
    pub text: Str,
}
