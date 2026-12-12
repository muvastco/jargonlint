use crate::model::{NameCase, NameSet, NameStyle, PathLimit, Portability};
use crate::shared::{Map, Pattern, Str};

#[derive(Debug)]
pub struct PathConfig {
    pub check: Vec<Str>,
    pub portable: Vec<Portability>,
    pub presets: Vec<Str>,
    pub set: NameSet,
    pub skip: Vec<Str>,
    pub word_kinds: Vec<Str>,
    pub cases: Map<Str, NameCase>,
    pub dot: Str,
    pub either: Str,
    pub kinds_of: Map<Str, Vec<Str>>,
    pub known_names: Vec<Str>,
    pub limits: PathLimit,
    pub preset: Map<Str, NameSet>,
    pub probe: Vec<Str>,
    pub short_words: Map<Str, Str>,
    pub skip_names: Vec<Str>,
    pub slash: Str,
    pub styles: Map<Str, NameStyle>,
    pub word: Pattern,
    pub kind_letters: Map<Str, Str>,
    pub word_sets: Map<Str, Vec<Str>>,
}
