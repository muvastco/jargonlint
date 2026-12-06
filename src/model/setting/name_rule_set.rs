use std::collections::HashMap;

use crate::model::{DerivedTag, NameCase, NameSet, NameStyle, Pattern, PortableRuleSet, Str};

#[derive(Debug)]
pub struct NameRuleSet {
    pub allowed_letters: Str,
    pub cases: HashMap<Str, NameCase>,
    pub derived: HashMap<Str, DerivedTag>,
    pub dot: Str,
    pub either: Str,
    pub negate: Str,
    pub portable: PortableRuleSet,
    pub presets: HashMap<Str, NameSet>,
    pub probe: Vec<Str>,
    pub short_words: HashMap<Str, Str>,
    pub slash: Str,
    pub styles: HashMap<Str, NameStyle>,
    pub tags: HashMap<Str, Str>,
    pub word: Pattern,
    pub word_prefixes: Vec<Str>,
}
