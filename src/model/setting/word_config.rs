use crate::model::Str;

#[derive(Debug)]
pub struct WordConfig {
    pub allowed: Vec<Str>,
    pub skip_longer_than: usize,
    pub skip_shorter_than: usize,
}
