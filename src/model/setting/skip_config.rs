use crate::shared::Str;

#[derive(Debug)]
pub struct SkipConfig {
    pub gitignored: bool,
    pub larger_than_bytes: u64,
    pub paths: Vec<Str>,
    pub smaller_than_bytes: u64,
}
