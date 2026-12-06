use std::collections::HashMap;

use crate::model::{DerivedTag, NameCase, NameSet, NameStyle, Pattern, PortableRuleSet, Str};

#[derive(Debug)]
pub struct NameRuleSet {
    pub cases: HashMap<Str, NameCase>,
    pub derived: HashMap<Str, DerivedTag>,
    pub dot: Str,
    pub either: Str,
    pub kinds_of: HashMap<Str, Vec<Str>>,
    pub portable: PortableRuleSet,
    pub presets: HashMap<Str, NameSet>,
    pub probe: Vec<Str>,
    pub short_words: HashMap<Str, Str>,
    pub skip: Vec<Str>,
    pub slash: Str,
    pub styles: HashMap<Str, NameStyle>,
    pub word: Pattern,
    pub word_kinds: HashMap<Str, Str>,
    pub word_prefixes: Vec<Str>,
    pub word_sets: HashMap<Str, Vec<Str>>,
}
