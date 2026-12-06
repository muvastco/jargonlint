use crate::model::{NameSet, Portability, Str};

#[derive(Debug)]
pub struct NameConfig {
    pub exclude: Vec<Str>,
    pub include: Vec<Str>,
    pub known_words_only: bool,
    pub portable: Vec<Portability>,
    pub presets: Vec<Str>,
    pub set: NameSet,
}
