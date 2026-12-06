use std::collections::HashMap;

use crate::models::{NameCase, NameSet, NameStyle, Pattern, PortableRules, Str};

#[derive(Debug)]
pub struct NameRules {
    pub cases: HashMap<Str, NameCase>,
    pub dot: Str,
    pub either: Str,
    pub portable: PortableRules,
    pub presets: HashMap<Str, NameSet>,
    pub probe: Vec<Str>,
    pub slash: Str,
    pub styles: HashMap<Str, NameStyle>,
    pub word: Pattern,
}
