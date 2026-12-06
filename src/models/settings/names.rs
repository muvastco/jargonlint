use crate::models::{NameSet, Str};

#[derive(Debug)]
pub struct Names {
    pub exclude: Vec<Str>,
    pub include: Vec<Str>,
    pub presets: Vec<Str>,
    pub set: NameSet,
}
