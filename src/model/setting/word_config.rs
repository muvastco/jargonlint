use crate::shared::Str;

#[derive(Debug)]
pub struct WordConfig {
    pub common: Vec<Str>,
    pub skip_longer_than: usize,
    pub skip_shorter_than: usize,
    pub terms: Vec<Str>,
}
