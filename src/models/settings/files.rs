use crate::models::Str;

#[derive(Debug)]
pub struct Files {
    pub exclude: Vec<Str>,
    pub include: Vec<Str>,
    pub skip_gitignored: bool,
    pub skip_larger_than_bytes: u64,
    pub skip_smaller_than_bytes: u64,
}
