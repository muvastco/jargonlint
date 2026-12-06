use crate::models::Str;

#[derive(Debug)]
pub struct Words {
    pub allowed: Vec<Str>,
    pub skip_longer_than: usize,
    pub skip_shorter_than: usize,
}
