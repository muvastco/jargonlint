use crate::model::Str;

#[derive(Debug)]
pub struct Embed {
    pub language: Str,
    pub places: Vec<usize>,
    pub text: Str,
}
