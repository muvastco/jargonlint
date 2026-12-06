use crate::models::{NameSet, Portability, Str};

#[derive(Debug)]
pub struct Names {
    pub exclude: Vec<Str>,
    pub include: Vec<Str>,
    pub known_words_only: bool,
    pub portable: Vec<Portability>,
    pub presets: Vec<Str>,
    pub set: NameSet,
}
