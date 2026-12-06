use std::collections::HashMap;

use crate::models::{NameRule, Pattern, Str};

#[derive(Debug)]
pub struct NameScope {
    pub ends: HashMap<Str, Vec<NameRule>>,
    pub files: Vec<NameRule>,
    pub fixed: Vec<Str>,
    pub folders: Vec<NameRule>,
    pub forbid: Vec<Str>,
    pub sigils: Vec<Pattern>,
}
