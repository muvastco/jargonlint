use crate::model::NameRule;
use crate::shared::{Map, Pattern, Str};

#[derive(Debug)]
pub struct NameScope {
    pub ends: Map<Str, Vec<NameRule>>,
    pub files: Vec<NameRule>,
    pub folders: Vec<NameRule>,
    pub forbid: Vec<Str>,
    pub sigils: Vec<Pattern>,
    pub skip: Vec<Str>,
}
