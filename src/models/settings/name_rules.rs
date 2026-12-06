use std::collections::HashMap;

use crate::models::{NameCase, NameSet, NameStyle, Str};

#[derive(Debug)]
pub struct NameRules {
    pub cases: HashMap<Str, NameCase>,
    pub presets: HashMap<Str, NameSet>,
    pub probe: Vec<Str>,
    pub styles: HashMap<Str, NameStyle>,
}
