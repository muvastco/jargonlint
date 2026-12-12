use crate::model::{NameCase, NameSet, NameStyle, PortableRuleSet};
use crate::shared::{Map, Pattern, Str};

#[derive(Debug)]
pub struct PathRuleSet {
    pub cases: Map<Str, NameCase>,
    pub dot: Str,
    pub either: Str,
    pub kinds_of: Map<Str, Vec<Str>>,
    pub known_names: Vec<Str>,
    pub portable: PortableRuleSet,
    pub presets: Map<Str, NameSet>,
    pub probe: Vec<Str>,
    pub short_words: Map<Str, Str>,
    pub skip: Vec<Str>,
    pub slash: Str,
    pub styles: Map<Str, NameStyle>,
    pub word: Pattern,
    pub word_kinds: Map<Str, Str>,
    pub word_sets: Map<Str, Vec<Str>>,
}
