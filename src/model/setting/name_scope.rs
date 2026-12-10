use crate::model::{Map, NameRule, Pattern, Str};

#[derive(Debug)]
pub struct NameScope {
    pub ends: Map<Str, Vec<NameRule>>,
    pub files: Vec<NameRule>,
    pub folders: Vec<NameRule>,
    pub forbid: Vec<Str>,
    pub sigils: Vec<Pattern>,
    pub skip: Vec<Str>,
}
