use crate::model::{NameSet, Portability};
use crate::shared::Str;

#[derive(Debug)]
pub struct PathConfig {
    pub check: Vec<Str>,
    pub portable: Vec<Portability>,
    pub presets: Vec<Str>,
    pub set: NameSet,
    pub skip: Vec<Str>,
    pub word_kinds: Vec<Str>,
}
